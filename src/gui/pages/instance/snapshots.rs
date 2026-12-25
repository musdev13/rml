//! The tab Snapshots, and taking and rolling back one.

use std::sync::Arc;

use iced::widget::{column, container, row};
use iced::{Center, Fill, Task};
use rmlib::extra::instances::{Change, RollbackPlan, SnapshotKind};

use super::load::Data;
use super::{InstancePage, Message as Page, Open, bar, form, unreadable};
use crate::gui::effect::{Do, Effect};
use crate::gui::icons::Icon;
use crate::gui::images::block;
use crate::gui::pages::Env;
use crate::gui::strings::{self, instance as words};
use crate::gui::widgets::button::{icon_button, text_button};
use crate::gui::widgets::clamp::clamp;
use crate::gui::widgets::data::{badge, list};
use crate::gui::widgets::dialog::{Confirm, Dialog};
use crate::gui::widgets::feedback::{self, Kind};
use crate::gui::widgets::input::{self, labelled};
use crate::gui::widgets::path;
use crate::gui::widgets::{Element, slot};
use crate::shared::text::{clean, sanitize};
use crate::shared::{Outcome, date, error, size};

const FIELD: &str = "instance-snapshot-message";

#[derive(Debug)]
pub(super) enum Dialogs {
    Take(String),
    Rollback {
        id: u64,
        /// Absent while it is made.
        plan: Option<Outcome<Arc<RollbackPlan>>>,
    },
}

#[derive(Clone, Debug)]
pub enum Message {
    AskTake,
    Text(String),
    Take,
    /// Without an id the newest.
    AskRollback(Option<u64>),
    Planned(u64, Outcome<Arc<RollbackPlan>>),
    Rollback(u64),
    AskDelete(u64),
    Delete(u64),
    Recover,
}

impl InstancePage {
    pub(super) fn snapshots_update(&mut self, message: Message, env: &Env) -> Effect<Page> {
        match message {
            Message::AskTake => {
                self.menu = None;
                self.open = Some(Open::Snapshots(Dialogs::Take(String::new())));
                return Self::focus(FIELD);
            }
            Message::Text(text) => {
                if let Some(Open::Snapshots(Dialogs::Take(old))) = &mut self.open {
                    *old = text;
                }
            }
            Message::Take => {
                let Some(Open::Snapshots(Dialogs::Take(text))) = &self.open else {
                    return Effect::none();
                };
                let text = text.trim().to_string();
                let name = self.name.clone();
                let title = format!("{} {}", words::snapshot(), sanitize(&name));
                return self.job(env, title, move |instances| {
                    let message = Some(text.as_str()).filter(|m| !m.is_empty());
                    let made = instances
                        .snapshots(&name)
                        .and_then(|s| s.create(message, |_| {}))
                        .map_err(error)?;
                    Ok(format!("snapshot {} saved", made.id))
                });
            }
            Message::AskRollback(id) => {
                self.menu = None;
                if let Some(refused) = self.refused(env) {
                    return refused;
                }
                let list = self.data.as_ref().and_then(|d| d.snapshots.as_ref().ok());
                let newest = list.and_then(|(list, _)| list.first()).map(|s| s.id);
                let Some(id) = id.or(newest) else {
                    return Effect::toast(Kind::Info, words::nothing_snapshot());
                };
                self.open = Some(Open::Snapshots(Dialogs::Rollback { id, plan: None }));
                let (name, instances) = (self.name.clone(), env.instances());
                return Do::Run(Task::future(async move {
                    let read = move || {
                        let plan = instances()?
                            .snapshots(&name)
                            .and_then(|s| s.plan_rollback(Some(id)));
                        plan.map(Arc::new).map_err(error)
                    };
                    let plan = tokio::task::spawn_blocking(read)
                        .await
                        .unwrap_or_else(|_| Err(strings::internal_error().into()));
                    Page::Snapshots(Message::Planned(id, plan))
                }))
                .into();
            }
            Message::Planned(of, made) => {
                if let Some(Open::Snapshots(Dialogs::Rollback { id, plan })) = &mut self.open
                    && *id == of
                {
                    *plan = Some(made);
                }
            }
            Message::Rollback(id) => {
                let name = self.name.clone();
                let title = format!("{} {}", words::roll_go(), sanitize(&name));
                return self.job(env, title, move |instances| {
                    let done = instances
                        .snapshots(&name)
                        .and_then(|s| s.rollback(id, |_| {}))
                        .map_err(error)?;
                    Ok(match done.previous {
                        Some(before) => {
                            format!("restored snapshot {id}; the state before is snapshot {before}")
                        }
                        None => format!("already as in snapshot {id}"),
                    })
                });
            }
            Message::AskDelete(id) => {
                let list = self.data.as_ref().and_then(|d| d.snapshots.as_ref().ok());
                let found = list.and_then(|(list, _)| list.iter().find(|s| s.id == id));
                let message = found.and_then(|s| s.message.as_deref());
                return Do::Confirm(Confirm {
                    title: words::delete_snapshot(id),
                    text: words::delete_snapshot_text(&clean(
                        message.unwrap_or(words::no_message()),
                    )),
                    button: words::delete_snapshot_word(),
                    danger: true,
                    word: None,
                    yes: Page::Snapshots(Message::Delete(id)),
                })
                .into();
            }
            Message::Delete(id) => {
                let name = self.name.clone();
                return self.job(env, words::delete_snapshot_word(), move |instances| {
                    instances
                        .snapshots(&name)
                        .and_then(|s| s.delete(id, |_| {}))
                        .map_err(error)?;
                    Ok(format!("deleted snapshot {id}"))
                });
            }
            Message::Recover => {
                let name = self.name.clone();
                return self.job(env, words::recover(), move |instances| {
                    instances
                        .snapshots(&name)
                        .and_then(|s| s.recover(|_| {}))
                        .map_err(error)?;
                    Ok(String::new())
                });
            }
        }
        Effect::none()
    }

    pub(super) fn snapshots_view<'a>(&'a self, env: &'a Env, data: &'a Data) -> Element<'a, Page> {
        let ui = &env.ui;
        let (snapshots, pending) = match &data.snapshots {
            Ok(found) => found,
            Err(e) => {
                return unreadable(env, e, data.instance.dir.join(".rml").join("snapshots"));
            }
        };
        let place = data.instance.dir.join(".rml").join("snapshots");
        let take = text_button(ui, words::take_go())
            .icon(Icon::Snapshot)
            .primary()
            .on_press(Page::Snapshots(Message::AskTake));
        let unfinished = pending.then(|| {
            let recover = text_button(ui, words::recover())
                .small()
                .on_press(Page::Snapshots(Message::Recover));
            feedback::banner(
                ui,
                Kind::Warning,
                words::unfinished(),
                words::unfinished_text(),
                Some(recover.into()),
            )
        });
        if snapshots.is_empty() {
            let empty = feedback::empty(
                ui,
                block("chest"),
                words::no_snapshots(),
                words::no_snapshots_text(),
                vec![take.into(), path::folder(ui, &place, Page::Path)],
            );
            return column![unfinished, empty].into();
        }
        let rows = snapshots.iter().map(|s| {
            let manual = s.kind == SnapshotKind::Manual;
            let (kind, tone) = if manual {
                (words::manual(), Some(ui.c.info))
            } else {
                (words::auto(), None)
            };
            let message = s.message.as_deref().map(clean);
            let title = row![
                clamp(ui, message.unwrap_or_else(|| words::no_message().into()), 1)
                    .font(ui.fonts.medium)
                    .shrink(),
                badge(ui, tone, None, kind)
            ]
            .spacing(8)
            .align_y(Center);
            let about = format!(
                "{} UTC · {} · {}",
                date(s.created),
                words::files(s.files),
                size(s.bytes)
            );
            let id = ui.text(s.id.to_string()).font(ui.fonts.mono);
            let back = text_button(ui, words::roll_back())
                .small()
                .icon(Icon::Undo)
                .on_press(Page::Snapshots(Message::AskRollback(Some(s.id))));
            let delete: Element<'a, Page> = if manual {
                let ask = Page::Snapshots(Message::AskDelete(s.id));
                icon_button(ui, Icon::Trash, words::delete_snapshot_word(), true, ask)
            } else {
                iced::widget::space().width(ui.size.control_small).into()
            };
            row![
                slot(ui, 36.0, id),
                column![title, ui.small(about)].width(Fill),
                back,
                delete
            ]
            .spacing(12)
            .align_y(Center)
            .padding([ui.size.row_y, 0.0])
            .into()
        });
        column![
            unfinished,
            bar(
                env,
                ui.muted(words::snapshots_text()),
                vec![take.into(), path::folder(ui, &place, Page::Path)]
            ),
            list(ui, rows)
        ]
        .spacing(12)
        .into()
    }
}

pub(super) fn dialog<'a>(env: &'a Env, open: &'a Dialogs) -> Dialog<'a, Page> {
    let ui = &env.ui;
    match open {
        Dialogs::Take(text) => {
            let field = input::field(ui, FIELD, words::message_example(), text, false, |t| {
                Page::Snapshots(Message::Text(t))
            })
            .on_submit(Page::Snapshots(Message::Take));
            let body = column![
                ui.muted(words::message_help()),
                labelled(ui, words::message(), field, None, None)
            ]
            .spacing(12);
            let go = (words::take_go(), false, Page::Snapshots(Message::Take));
            form(env, words::take_title(), body, Some(go))
        }
        Dialogs::Rollback { id, plan } => {
            let changes: Element<'a, Page> = match plan {
                None => ui.muted(words::checking()).into(),
                Some(Err(e)) => ui.text(e.as_str()).color(ui.c.error.text).into(),
                Some(Ok(plan)) => {
                    let lines = plan.changes.iter().take(200).map(|change| {
                        let (tone, word, path) = match change {
                            Change::Add(path) => (ui.c.success, "restore", path),
                            Change::Replace(path) => (ui.c.info, "replace", path),
                            Change::Remove(path) => (ui.c.error, "remove", path),
                        };
                        row![
                            badge(ui, Some(tone), None, word),
                            container(ui.text(clean(path))).width(Fill)
                        ]
                        .spacing(8)
                        .into()
                    });
                    let left = plan.changes.len().saturating_sub(200);
                    let left = (left > 0).then(|| ui.muted(format!("and {left} more")));
                    column![column(lines).spacing(6), left].spacing(6).into()
                }
            };
            let ready = matches!(plan, Some(Ok(_)));
            let go = ready.then(|| {
                let message = Page::Snapshots(Message::Rollback(*id));
                (words::roll_go(), false, message)
            });
            let body = column![changes, ui.muted(words::roll_note())].spacing(12);
            form(env, words::roll_title(*id), body, go)
        }
    }
}
