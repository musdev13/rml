//! The list of your own servers, and of those in the games' multiplayer lists.

use std::sync::Arc;
use std::time::Duration;

use iced::widget::{column, container, row, space};
use iced::{Center, Fill, Task};
use rmlib::extra::instances::Instances;
use rmlib::extra::server::ServerState;

use super::{Control, Pending, Row, background, controls, note, read_row, servers};
use crate::gui::effect::{Do, Effect};
use crate::gui::games::Spec;
use crate::gui::icons::Icon;
use crate::gui::images::block;
use crate::gui::pages::{Env, Header, Page};
use crate::gui::route::{Route, ServerTab};
use crate::gui::strings::{self, hosting as words};
use crate::gui::tasks::Changed;
use crate::gui::widgets::button::{link, text_button};
use crate::gui::widgets::clamp::clamp;
use crate::gui::widgets::data::{list, section, section_with_field};
use crate::gui::widgets::feedback;
use crate::gui::widgets::input::search;
use crate::gui::widgets::path::{self, Act};
use crate::gui::widgets::{Element, picture, slot};
use crate::shared::Outcome;
use crate::shared::content::{self, ContentKind};
use crate::shared::images::Source;
use crate::shared::library::{self, TargetKind};
use crate::shared::text::sanitize;

/// An entry of the multiplayer list of an instance.
#[derive(Clone, Debug)]
pub struct Joined {
    instance: String,
    name: String,
    address: String,
    hidden: bool,
}

fn joined(instances: &Instances) -> Vec<Joined> {
    let targets = library::rows(instances, Vec::new(), true).unwrap_or_default();
    let mut all = Vec::new();
    for row in targets {
        let target = row.target;
        if target.kind != TargetKind::Instance {
            continue;
        }
        let rows = content::rows(&target, ContentKind::Servers).unwrap_or_default();
        all.extend(rows.into_iter().filter_map(|entry| {
            let server = entry.server?;
            Some(Joined {
                instance: target.name.clone(),
                name: sanitize(&server.name),
                address: server.address,
                hidden: !entry.enabled,
            })
        }));
    }
    all
}

fn read(servers: &rmlib::extra::server::Servers, known: &[Arc<Row>]) -> Outcome<Vec<Arc<Row>>> {
    let names = servers.names().map_err(crate::shared::error)?;
    let rows = names.iter().map(|name| {
        let known = known.iter().find(|r| &r.name == name);
        Arc::new(read_row(servers, name, known.map(Arc::as_ref)))
    });
    Ok(rows.collect())
}

#[derive(Default)]
pub struct Servers {
    rows: Option<Vec<Arc<Row>>>,
    error: Option<String>,
    joined: Vec<Joined>,
    filter: String,
    pending: Pending,
    /// How often the list was asked for: only the last answer counts.
    asked: u64,
    /// A question is out, so the next tick asks none.
    reading: bool,
}

#[derive(Clone, Debug)]
pub enum Message {
    Loaded(u64, Outcome<Vec<Arc<Row>>>),
    Joined(Vec<Joined>),
    Reload,
    Filter(String),
    Open(String, ServerTab),
    New,
    Control(Control),
    Play(String, String),
    Path(Act),
}

impl Servers {
    fn load(&mut self, env: &Env) -> Effect<Message> {
        self.asked += 1;
        self.reading = true;
        let (asked, servers) = (self.asked, servers(env));
        let known = self.rows.clone().unwrap_or_default();
        Do::Run(Task::future(async move {
            let rows = background(move || read(&servers()?, &known)).await;
            Message::Loaded(asked, rows)
        }))
        .into()
    }

    fn pictures(&self) -> Effect<Message> {
        let rows = self.rows.iter().flatten();
        let pictures = rows.filter_map(|row| row.icon.clone());
        Effect(pictures.map(|p| Do::Image(Source::File(p))).collect())
    }

    fn row<'a>(&'a self, env: &'a Env, server: &'a Arc<Row>) -> Element<'a, Message> {
        let ui = &env.ui;
        let own = server
            .icon
            .clone()
            .and_then(|p| env.images.get(&Source::File(p)));
        let lead = slot(
            ui,
            48.0,
            picture(own.unwrap_or_else(|| block("server")), 48.0),
        );
        let name = link(
            ui,
            server.name.as_str(),
            ui.md(),
            ui.c.title,
            Message::Open(server.name.clone(), ServerTab::Console),
        );
        if let Some(broken) = &server.broken {
            let words = column![name, note(ui, Icon::Error, ui.c.error.text, broken.clone())];
            return row![lead, words.spacing(4)]
                .spacing(12)
                .padding([10, 0])
                .align_y(Center)
                .into();
        }
        let about = column![name, ui.small(server.runs()).color(ui.c.text_muted)]
            .spacing(2)
            .width(Fill);
        let players = if server.state == ServerState::Running {
            words::online(server.players.len(), &server.max_players)
        } else {
            strings::nothing().into()
        };
        let address = server.lan.first().cloned();
        let address = address.unwrap_or_else(|| server.join_address());
        let wide = ui.page_width() >= 720.0;
        let buttons = controls(ui, server, self.pending.of(&server.name), Message::Control);
        let open = text_button(ui, words::open())
            .ghost()
            .on_press(Message::Open(server.name.clone(), ServerTab::Console));
        let buttons = row(buttons)
            .push(open)
            .push(path::small(
                ui,
                Act::Open(server.dir.clone()),
                Message::Path,
            ))
            .spacing(8)
            .align_y(Center);
        let state = container(server.state(ui)).width(96);
        let top: Element<_> = if wide {
            row![
                lead,
                about,
                state,
                container(ui.small(players)).width(100),
                container(clamp(ui, address, 1).size(ui.sm())).width(150),
                container(buttons).align_right(240),
            ]
            .spacing(12)
            .align_y(Center)
            .into()
        } else {
            column![
                row![lead, about, state].spacing(12).align_y(Center),
                row![
                    ui.small(players),
                    ui.small(address),
                    space().width(Fill),
                    buttons
                ]
                .spacing(12)
                .align_y(Center)
            ]
            .spacing(8)
            .into()
        };
        let crash = server
            .crash
            .as_ref()
            .map(|(why, fix)| note(ui, Icon::Crash, ui.c.error.text, format!("{why} {fix}")));
        let exit = (server.state == ServerState::Crashed && server.crash.is_none())
            .then(|| server.exit.as_deref())
            .flatten()
            .map(|exit| note(ui, Icon::Crash, ui.c.error.text, words::exit(exit)));
        let orphan = (server.state == ServerState::Orphaned).then(|| {
            note(
                ui,
                Icon::Warning,
                ui.c.error.text,
                words::orphan_text().into(),
            )
        });
        let open_to_all = server.open.then(|| {
            note(
                ui,
                Icon::Warning,
                ui.c.warning.text,
                words::open_warning().into(),
            )
        });
        column![top, crash, exit, orphan, open_to_all]
            .spacing(6)
            .padding([10, 0])
            .into()
    }

    fn joined<'a>(&'a self, env: &'a Env) -> Option<Element<'a, Message>> {
        let ui = &env.ui;
        if self.joined.is_empty() {
            return None;
        }
        let rows = self.joined.iter().map(|entry| {
            let hidden = if entry.hidden {
                format!(" · {}", words::hidden_entry())
            } else {
                String::new()
            };
            let about = words::join_from(&entry.instance, &sanitize(&entry.address));
            let about = format!("{about}{hidden}");
            let text = column![
                clamp(ui, entry.name.as_str(), 1),
                clamp(ui, about, 1).size(ui.sm()).color(ui.c.text_muted)
            ]
            .width(Fill);
            let join = text_button(ui, words::join())
                .icon(Icon::Play)
                .small()
                .on_press(Message::Play(entry.instance.clone(), entry.address.clone()));
            row![text, join]
                .spacing(12)
                .padding([8, 0])
                .align_y(Center)
                .into()
        });
        let head = column![
            ui.small(words::joined_text()).color(ui.c.text_quiet),
            list(ui, rows)
        ]
        .spacing(6);
        Some(section(ui, words::joined(), None, None, head))
    }
}

impl Page for Servers {
    type Message = Message;

    fn open(&mut self, _: &Route, env: &Env) -> Effect<Message> {
        let instances = env.instances();
        let others = Do::Run(Task::future(async move {
            let read = background(move || Ok(joined(&instances()?))).await;
            Message::Joined(read.unwrap_or_default())
        }));
        self.load(env).and(others)
    }

    fn update(&mut self, message: Message, env: &Env) -> Effect<Message> {
        match message {
            Message::Path(act) => return act.effect(),
            Message::Loaded(asked, _) if asked != self.asked => {}
            Message::Loaded(_, Ok(rows)) => {
                let new = self.rows.as_ref().is_none_or(|old| {
                    old.len() != rows.len() || old.iter().zip(&rows).any(|(a, b)| a.icon != b.icon)
                });
                (self.rows, self.error, self.reading) = (Some(rows), None, false);
                if new {
                    return self.pictures();
                }
            }
            Message::Loaded(_, Err(e)) => {
                (self.rows, self.error, self.reading) = (None, Some(e), false);
            }
            Message::Joined(joined) => self.joined = joined,
            Message::Reload => {
                self.error = None;
                return self.load(env);
            }
            Message::Filter(text) => self.filter = text,
            Message::Open(name, tab) => return Do::Go(Route::Server { name, tab }).into(),
            Message::New => return Do::Go(Route::ServerNew).into(),
            Message::Control(control) => {
                let done = matches!(control, Control::Done(..));
                let effect = self.pending.update(control).map(Message::Control);
                return if done {
                    effect.and_all(self.load(env))
                } else {
                    effect
                };
            }
            Message::Play(instance, address) => {
                let spec = Spec::instance(&instance, sanitize(&address), false)
                    .with(["--server", &address]);
                return Do::Play(spec).into();
            }
        }
        Effect::none()
    }

    fn changed(&mut self, what: Changed, env: &Env) -> Effect<Message> {
        match what {
            Changed::Servers => self.load(env),
            Changed::Library => Effect::none(),
        }
    }

    fn every(&self) -> Option<Duration> {
        Some(Duration::from_secs(1))
    }

    fn poll(&mut self, env: &Env) -> Effect<Message> {
        if self.reading {
            Effect::none()
        } else {
            self.load(env)
        }
    }

    fn header<'a>(&'a self, env: &'a Env) -> Header<'a, Message> {
        let ui = &env.ui;
        let running: Vec<&str> = self
            .rows
            .iter()
            .flatten()
            .filter(|r| r.state.is_active() && r.broken.is_none())
            .map(|r| r.name.as_str())
            .collect();
        let subtitle = if running.is_empty() {
            String::new()
        } else {
            format!("{}: {}", words::running(), running.join(", "))
        };
        let new = text_button(ui, words::new())
            .icon(Icon::Plus)
            .primary()
            .on_press(Message::New);
        Header {
            subtitle,
            actions: vec![new.into()],
            ..Header::new(strings::nav_servers())
        }
    }

    fn view<'a>(&'a self, env: &'a Env) -> Element<'a, Message> {
        let ui = &env.ui;
        if let Some(error) = &self.error {
            let again = text_button(ui, strings::try_again())
                .icon(Icon::Refresh)
                .on_press(Message::Reload);
            return feedback::failed(ui, words::unreadable(), error, vec![again.into()]);
        }
        let Some(rows) = &self.rows else {
            return feedback::loading_tiles(ui, 1, 6);
        };
        let own: Element<_> = if rows.is_empty() {
            let new = text_button(ui, words::new())
                .icon(Icon::Plus)
                .primary()
                .on_press(Message::New);
            feedback::empty(
                ui,
                block("server"),
                words::none(),
                words::none_text(),
                vec![new.into()],
            )
        } else {
            let filter = self.filter.to_lowercase();
            let shown = rows
                .iter()
                .filter(|r| r.name.to_lowercase().contains(&filter))
                .map(|r| self.row(env, r));
            let field = search(
                ui,
                "servers-filter",
                words::filter(),
                &self.filter,
                256.0,
                Message::Filter,
            );
            let care: Vec<Element<_>> = rows
                .iter()
                .filter(|r| matches!(r.state, ServerState::Crashed | ServerState::Orphaned))
                .map(|r| {
                    let text = match &r.crash {
                        _ if r.state == ServerState::Orphaned => words::orphan_text().to_string(),
                        Some((why, fix)) => format!("{why} {fix}"),
                        None => words::exit(r.exit.as_deref().unwrap_or(strings::nothing())),
                    };
                    let text = format!("{}: {text}", r.name);
                    let text = container(note(ui, Icon::Warning, ui.c.error.text, text));
                    let open = text_button(ui, words::open())
                        .small()
                        .on_press(Message::Open(r.name.clone(), ServerTab::Console));
                    row![text.width(Fill), open]
                        .spacing(12)
                        .align_y(Center)
                        .into()
                })
                .collect();
            let care = (!care.is_empty()).then(|| {
                let title = ui.strong(words::care()).color(ui.c.title);
                column![title, column(care).spacing(8)].spacing(8)
            });
            let content = column![
                care,
                list(ui, shown),
                note(ui, Icon::Info, ui.c.text_quiet, words::goes_on().into())
            ]
            .spacing(12);
            section_with_field(ui, words::yours(), Some(rows.len()), field, content)
        };
        column![own, self.joined(env)].spacing(32).into()
    }

    fn key(&mut self, key: &iced::keyboard::Key, _: &Env) -> Effect<Message> {
        match key.as_ref() {
            iced::keyboard::Key::Character("/") => Do::Run(iced::widget::operation::focus(
                iced::widget::Id::new("servers-filter"),
            ))
            .into(),
            _ => Effect::none(),
        }
    }
}
