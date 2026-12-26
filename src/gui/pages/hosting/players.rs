//! The tab Players: who is online, the whitelist, operators and bans.

use iced::widget::{column, container, row};
use iced::{Center, Fill, Task};
use rmlib::extra::server::{PlayerAction, PlayerDone, PlayerList, ServerState, Servers};

use super::server::{Message as Page, Open, ServerPage, form};
use super::{Row, background, servers};
use crate::gui::effect::{Do, Effect};
use crate::gui::pages::Env;
use crate::gui::strings::hosting as words;
use crate::gui::tasks::{Changed, Job};
use crate::gui::widgets::Element;
use crate::gui::widgets::button::text_button;
use crate::gui::widgets::clamp::clamp;
use crate::gui::widgets::data::{columns, list, section};
use crate::gui::widgets::dialog::{Confirm, Dialog};
use crate::gui::widgets::feedback::Kind;
use crate::gui::widgets::input::{self, switch};
use crate::gui::widgets::tiles::tiles;
use crate::shared::text::sanitize;
use crate::shared::{Outcome, error};

#[derive(Debug, Default, PartialEq)]
pub struct Lists {
    /// Name and note of each entry, in the order of [`PlayerList::ALL`].
    entries: [Vec<(String, String)>; 4],
    whitelisted_only: bool,
}

pub(super) fn read(servers: &Servers, name: &str) -> Lists {
    let Ok(server) = servers.get(name) else {
        return Lists::default();
    };
    let whitelisted_only = server.properties().is_ok_and(|p| {
        p.get("white-list")
            .is_some_and(|v| v.trim().eq_ignore_ascii_case("true"))
    });
    let entries = PlayerList::ALL.map(|list| {
        let entries = server.players(list).unwrap_or_default();
        entries
            .into_iter()
            .map(|e| (sanitize(&e.name), sanitize(&e.note)))
            .collect()
    });
    Lists {
        entries,
        whitelisted_only,
    }
}

#[derive(Default)]
pub struct State {
    whitelist: String,
    op: String,
    ban: String,
}

/// A kick or ban that waits for its reason.
#[derive(Debug)]
pub struct Ask {
    action: PlayerAction,
    who: String,
    reason: String,
}

#[derive(Clone, Copy, Debug)]
pub enum Field {
    Whitelist,
    Op,
    Ban,
}

#[derive(Clone, Debug)]
pub enum Message {
    Type(Field, String),
    Add(Field),
    /// Asks what has to be asked first.
    Ask(PlayerAction, String),
    Reason(String),
    Confirmed,
    Do(PlayerAction, Option<String>, Option<String>),
    Done(Outcome<String>),
}

fn run(
    servers: Servers,
    name: &str,
    action: PlayerAction,
    who: Option<&str>,
    why: Option<&str>,
) -> Outcome<String> {
    let done = servers
        .player_action(name, action, who, why)
        .map_err(error)?;
    Ok(match done {
        PlayerDone::Sent(_) => words::sent().into(),
        PlayerDone::Removed => words::removed().into(),
    })
}

impl ServerPage {
    pub(super) fn players_update(&mut self, message: Message, env: &Env) -> Effect<Page> {
        match message {
            Message::Type(field, text) => *self.players.field(field) = text,
            Message::Add(field) => {
                let typed = self.players.field(field);
                let who = typed.trim().to_string();
                if who.is_empty() {
                    return Effect::none();
                }
                typed.clear();
                let ip = who.parse::<std::net::IpAddr>().is_ok();
                let action = match field {
                    Field::Whitelist => PlayerAction::WhitelistAdd,
                    Field::Op => PlayerAction::Op,
                    Field::Ban if ip => PlayerAction::BanIp,
                    Field::Ban => PlayerAction::Ban,
                };
                return self.players_update(Message::Ask(action, who), env);
            }
            Message::Ask(action, who) => match action {
                PlayerAction::Kick | PlayerAction::Ban | PlayerAction::BanIp => {
                    self.open = Some(Open::Players(Ask {
                        action,
                        who,
                        reason: String::new(),
                    }));
                }
                PlayerAction::Op => {
                    return Do::Confirm(Confirm {
                        title: words::op_what(&sanitize(&who)),
                        text: words::op_text().into(),
                        button: words::make_op(),
                        danger: false,
                        word: None,
                        yes: Page::Players(Message::Do(action, Some(who), None)),
                    })
                    .into();
                }
                _ => return self.players_update(Message::Do(action, Some(who), None), env),
            },
            Message::Reason(text) => {
                if let Some(Open::Players(ask)) = &mut self.open {
                    ask.reason = text;
                }
            }
            Message::Confirmed => {
                if let Some(Open::Players(ask)) = self.open.take() {
                    let why = Some(ask.reason.trim().to_string()).filter(|r| !r.is_empty());
                    let message = Message::Do(ask.action, Some(ask.who), why);
                    return self.players_update(message, env);
                }
            }
            Message::Do(action, who, why) => {
                let (servers, name) = (servers(env), self.name.clone());
                let work = move || run(servers()?, &name, action, who.as_deref(), why.as_deref());
                // A stopped server has its files changed, so that waits its turn
                if self.off() {
                    let title = words::saving(&self.name);
                    return Do::Start(Job::files(title, Changed::Servers, work)).into();
                }
                return Do::Run(Task::future(async move {
                    Page::Players(Message::Done(background(work).await))
                }))
                .into();
            }
            Message::Done(Ok(text)) => {
                return Effect::toast(Kind::Success, text).and_all(self.load(env));
            }
            Message::Done(Err(e)) => return Effect::toast(Kind::Error, e),
        }
        Effect::none()
    }

    pub(super) fn players_view<'a>(
        &'a self,
        env: &'a Env,
        server: &'a Row,
        lists: &'a Lists,
    ) -> Element<'a, Page> {
        let ui = &env.ui;
        let running = server.state == ServerState::Running;
        let page = |m: Message| Page::Players(m);
        let small = |label, action, who: &str| {
            text_button(ui, label)
                .small()
                .ghost()
                .on_press(page(Message::Ask(action, who.to_string())))
        };
        let person = |who: &'a str, note: &'a str, buttons: Vec<Element<'a, Page>>| {
            let text = column![
                clamp(ui, who, 1),
                (!note.is_empty()).then(|| clamp(ui, note, 2).size(ui.sm()).color(ui.c.text_muted))
            ]
            .width(Fill);
            Element::from(
                row![text, row(buttons).spacing(4)]
                    .spacing(8)
                    .padding([6, 0])
                    .align_y(Center),
            )
        };
        let adder = |field: Field, value: &'a str, id, hint| {
            let input = input::field(ui, id, hint, value, false, move |t| {
                page(Message::Type(field, t))
            })
            .on_input_maybe(running.then_some(move |t| page(Message::Type(field, t))))
            .on_submit_maybe(running.then(|| page(Message::Add(field))));
            let add = text_button(ui, words::add())
                .on_press_maybe(running.then(|| page(Message::Add(field))));
            Element::from(row![input, add].spacing(8).align_y(Center))
        };
        let empty = || Element::from(ui.muted(words::empty_list()));
        let rows = |all: Vec<Element<'a, Page>>| {
            if all.is_empty() {
                empty()
            } else {
                list(ui, all)
            }
        };

        let online: Vec<_> = if running {
            server
                .players
                .iter()
                .map(|p| {
                    let op = lists.entries[1].iter().any(|e| &e.0 == p);
                    let (toggle, label) = if op {
                        (PlayerAction::Deop, words::deop())
                    } else {
                        (PlayerAction::Op, words::make_op())
                    };
                    person(
                        p,
                        "",
                        vec![
                            small(words::kick(), PlayerAction::Kick, p).into(),
                            small(label, toggle, p).into(),
                            small(words::ban(), PlayerAction::Ban, p).into(),
                        ],
                    )
                })
                .collect()
        } else {
            Vec::new()
        };
        let online = section(
            ui,
            words::online_word(),
            running.then_some(server.players.len()),
            None,
            if running {
                rows(online)
            } else {
                ui.muted(words::while_running()).into()
            },
        );

        let white = switch(ui, words::on(), lists.whitelisted_only, move |on| {
            let action = if on {
                PlayerAction::WhitelistOn
            } else {
                PlayerAction::WhitelistOff
            };
            page(Message::Do(action, None, None))
        });
        let entries = |n: usize, action, label: &'static str| {
            lists.entries[n]
                .iter()
                .map(|(who, note)| person(who, note, vec![small(label, action, who).into()]))
                .collect::<Vec<_>>()
        };
        let whitelist = section(
            ui,
            words::whitelist(),
            Some(lists.entries[0].len()),
            running.then_some(white),
            column![
                adder(
                    Field::Whitelist,
                    &self.players.whitelist,
                    "add-white",
                    words::player_name()
                ),
                rows(entries(0, PlayerAction::WhitelistRemove, words::remove()))
            ]
            .spacing(8),
        );
        let ops = section(
            ui,
            words::operators(),
            Some(lists.entries[1].len()),
            None,
            column![
                adder(Field::Op, &self.players.op, "add-op", words::player_name()),
                rows(entries(1, PlayerAction::Deop, words::deop()))
            ]
            .spacing(8),
        );
        let mut banned = entries(2, PlayerAction::Pardon, words::pardon());
        banned.extend(entries(3, PlayerAction::PardonIp, words::pardon()));
        let bans = section(
            ui,
            words::bans(),
            Some(banned.len()),
            None,
            column![
                adder(
                    Field::Ban,
                    &self.players.ban,
                    "add-ban",
                    words::name_or_ip()
                ),
                rows(banned)
            ]
            .spacing(8),
        );
        let note = (!running).then(|| ui.muted(words::lists_stopped()));
        let all = tiles(
            ui,
            columns(ui, 360.0).min(2),
            [online, whitelist, ops, bans].map(|s| container(s).width(Fill).into()),
        );
        column![note, all].spacing(12).into()
    }
}

impl State {
    fn field(&mut self, field: Field) -> &mut String {
        match field {
            Field::Whitelist => &mut self.whitelist,
            Field::Op => &mut self.op,
            Field::Ban => &mut self.ban,
        }
    }
}

pub(super) fn dialog<'a>(env: &'a Env, ask: &'a Ask) -> Dialog<'a, Page> {
    let ui = &env.ui;
    let who = sanitize(&ask.who);
    let (title, text, label) = match ask.action {
        PlayerAction::Kick => (format!("{} {who}?", words::kick()), None, words::kick()),
        _ => (words::ban_what(&who), Some(words::ban_text()), words::ban()),
    };
    let reason = input::field(ui, "reason", "", &ask.reason, false, |t| {
        Page::Players(Message::Reason(t))
    })
    .on_submit(Page::Players(Message::Confirmed));
    let body = column![
        text.map(|t| ui.muted(t)),
        input::labelled(ui, words::reason(), reason, None, None)
    ]
    .spacing(12);
    let button = text_button(ui, label)
        .danger()
        .on_press(Page::Players(Message::Confirmed));
    form(env, title, body, vec![button.into()])
}
