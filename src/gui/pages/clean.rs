//! What can be removed from the shared directories, and removing it.

use std::sync::{Arc, Mutex, PoisonError};

use iced::widget::{column, container, row, space};
use iced::{Center, Fill};
use rmlib::extra::instances::{CleanDirs, CleanItem, CleanOptions, Instances, clean, plan_cleanup};
use serde_json::json;

use super::{Env, Header, Page, blocking};
use crate::gui::effect::{Do, Effect};
use crate::gui::icons::Icon;
use crate::gui::images::block;
use crate::gui::route::{Route, Section};
use crate::gui::strings::size;
use crate::gui::strings::{self, clean as words};
use crate::gui::tasks::{Changed, Job};
use crate::gui::widgets::Element;
use crate::gui::widgets::button::{surface, text_button};
use crate::gui::widgets::data::{list, section};
use crate::gui::widgets::dialog::Confirm;
use crate::gui::widgets::feedback::{self, Kind};
use crate::gui::widgets::forms::{card, check};
use crate::shared::{Outcome, error};

/// Items of a category that are listed; the rest are counted.
const LISTED: usize = 20;

#[derive(Clone, Debug)]
pub struct Item {
    pub category: &'static str,
    pub path: String,
    pub bytes: u64,
}

#[derive(Clone, Debug, Default)]
pub struct Plan {
    pub items: Vec<Item>,
    /// Categories left alone, and why.
    pub refused: Vec<(&'static str, String)>,
    /// What the unused versions would add.
    pub versions: u64,
}

impl Plan {
    fn total(&self) -> u64 {
        self.items.iter().map(|i| i.bytes).sum()
    }

    /// Name, count and size of each category, in the order of `rmlib`.
    fn categories(&self) -> Vec<(&'static str, usize, u64)> {
        let mut found: Vec<(&'static str, usize, u64)> = Vec::new();
        for item in &self.items {
            match found.iter_mut().find(|c| c.0 == item.category) {
                Some(c) => (c.1, c.2) = (c.1 + 1, c.2 + item.bytes),
                None => found.push((item.category, 1, item.bytes)),
            }
        }
        found
    }

    /// As `rml clean -j` prints it.
    fn json(&self) -> String {
        let items = self
            .items
            .iter()
            .map(|i| json!({"category": i.category, "path": i.path, "bytes": i.bytes}));
        let refused = self
            .refused
            .iter()
            .map(|(category, reason)| json!({"category": category, "reason": reason}));
        json!({
            "dry_run": true,
            "total_bytes": self.total(),
            "items": items.collect::<Vec<_>>(),
            "refused": refused.collect::<Vec<_>>(),
            "failed": [],
        })
        .to_string()
    }
}

fn item(item: &CleanItem) -> Item {
    Item {
        category: item.category.as_str(),
        path: crate::shared::text::sanitize(&item.path.to_string_lossy()),
        bytes: item.bytes,
    }
}

fn options(versions: bool) -> CleanOptions {
    let mut options = CleanOptions::default();
    options.versions = versions;
    options
}

fn places(env: &Env) -> impl FnOnce() -> Outcome<(Instances, CleanDirs)> + Send + 'static {
    let instances = env.instances();
    let sandbox = env.sandbox();
    move || {
        let dirs = match sandbox {
            Some(root) => CleanDirs {
                versions: root.join("versions"),
                libs: root.join("libs"),
                assets: root.join("assets"),
                runtime: root.join("runtime"),
                auth: root.join("auth"),
            },
            None => CleanDirs::load().map_err(error)?,
        };
        Ok((instances()?, dirs))
    }
}

fn plan(instances: &Instances, dirs: &CleanDirs, versions: bool) -> Outcome<Plan> {
    let with = plan_cleanup(instances, dirs, &options(true)).map_err(error)?;
    let without = plan_cleanup(instances, dirs, &options(false)).map_err(error)?;
    let more = with.total_bytes().saturating_sub(without.total_bytes());
    let chosen = if versions { with } else { without };
    Ok(Plan {
        items: chosen.items.iter().map(item).collect(),
        refused: chosen
            .refused
            .iter()
            .map(|(category, reason)| (category.as_str(), crate::shared::text::clean(reason)))
            .collect(),
        versions: more,
    })
}

/// What a cleaning did.
#[derive(Clone, Debug, Default)]
pub struct Report {
    bytes: u64,
    removed: usize,
    failed: Vec<String>,
}

#[derive(Default)]
pub struct Clean {
    plan: Option<Outcome<Plan>>,
    versions: bool,
    asked: u64,
    open: Vec<&'static str>,
    /// Where the job leaves what it did.
    done: Arc<Mutex<Option<Report>>>,
    report: Option<Report>,
}

#[derive(Clone, Debug)]
pub enum Message {
    Planned(u64, Outcome<Plan>),
    Again,
    Versions(bool),
    Open(&'static str),
    AskRemove,
    Remove,
    Copy,
}

impl Clean {
    fn load(&mut self, env: &Env) -> Effect<Message> {
        self.asked += 1;
        self.plan = None;
        let (asked, versions, places) = (self.asked, self.versions, places(env));
        blocking(
            move || {
                let (instances, dirs) = places()?;
                plan(&instances, &dirs, versions)
            },
            move |r| Message::Planned(asked, r),
        )
    }

    /// Nothing is removed before this question is answered.
    fn ask(&self) -> Effect<Message> {
        let Some(Ok(plan)) = &self.plan else {
            return Effect::none();
        };
        if plan.items.is_empty() {
            return Effect::none();
        }
        let named: Vec<String> = plan
            .categories()
            .iter()
            .map(|(id, _, bytes)| format!("{}: {}", words::category(id), size(*bytes)))
            .collect();
        Do::Confirm(Confirm {
            title: words::title(&size(plan.total())),
            text: words::text(plan.items.len(), &named.join(", ")),
            button: words::button(),
            danger: true,
            word: None,
            yes: Message::Remove,
        })
        .into()
    }
}

impl Page for Clean {
    type Message = Message;

    fn open(&mut self, _: &Route, env: &Env) -> Effect<Message> {
        self.report = self.take().or(self.report.take());
        self.load(env)
    }

    fn changed(&mut self, what: Changed, env: &Env) -> Effect<Message> {
        match what {
            Changed::Library => {
                self.report = self.take().or(self.report.take());
                self.load(env)
            }
            Changed::Servers => Effect::none(),
        }
    }

    fn update(&mut self, message: Message, env: &Env) -> Effect<Message> {
        match message {
            Message::Planned(asked, _) if asked != self.asked => {}
            Message::Planned(_, plan) => self.plan = Some(plan),
            Message::Again => {
                self.report = None;
                return self.load(env);
            }
            Message::Versions(versions) => {
                self.versions = versions;
                return self.load(env);
            }
            Message::Open(category) => match self.open.iter().position(|c| *c == category) {
                Some(at) => {
                    self.open.remove(at);
                }
                None => self.open.push(category),
            },
            Message::AskRemove => return self.ask(),
            Message::Remove => {
                self.report = None;
                let (versions, places) = (self.versions, places(env));
                let done = Arc::clone(&self.done);
                let work = move || {
                    let (instances, dirs) = places()?;
                    let report = clean(&instances, &dirs, &options(versions)).map_err(error)?;
                    let report = Report {
                        bytes: report.removed.iter().map(|i| i.bytes).sum(),
                        removed: report.removed.len(),
                        failed: report
                            .failed
                            .iter()
                            .map(|(path, e)| {
                                crate::shared::text::clean(&format!("{}: {e}", path.display()))
                            })
                            .collect(),
                    };
                    let text = words::freed(&size(report.bytes), report.removed);
                    let failed = report.failed.len();
                    *done.lock().unwrap_or_else(PoisonError::into_inner) = Some(report);
                    match failed {
                        0 => Ok(text),
                        n => Err(format!("{text}; {}", words::failures(n))),
                    }
                };
                let job = Job::files(words::cleaning(), Changed::Library, work);
                return Do::Start(job).into();
            }
            Message::Copy => {
                if let Some(Ok(plan)) = &self.plan {
                    return Do::Run(iced::clipboard::write(plan.json())).into();
                }
            }
        }
        Effect::none()
    }

    fn header<'a>(&'a self, env: &'a Env) -> Header<'a, Message> {
        let ui = &env.ui;
        let copy = text_button(ui, words::copy_json())
            .icon(Icon::Copy)
            .ghost()
            .on_press_maybe(matches!(self.plan, Some(Ok(_))).then_some(Message::Copy));
        let again = text_button(ui, words::again())
            .icon(Icon::Refresh)
            .on_press(Message::Again);
        Header {
            subtitle: words::subtitle().into(),
            actions: vec![copy.into(), again.into()],
            ..Header::new(Section::Clean.title())
        }
    }

    fn view<'a>(&'a self, env: &'a Env) -> Element<'a, Message> {
        let ui = &env.ui;
        let result = self.report.as_ref().map(|report| {
            let title = words::freed(&size(report.bytes), report.removed);
            let failed = (!report.failed.is_empty()).then(|| {
                let lines = report.failed.iter().map(|f| ui.small(f.as_str()).into());
                section(ui, words::failed_items(), None, None, column(lines))
            });
            column![card(ui, ui.strong(title).color(ui.c.success.text)), failed].spacing(8)
        });
        let body: Element<'a, Message> = match &self.plan {
            None => feedback::loading_tiles(ui, 1, 5),
            Some(Err(e)) => {
                let again = text_button(ui, strings::try_again())
                    .icon(Icon::Refresh)
                    .on_press(Message::Again);
                feedback::failed(ui, words::failed(), e, vec![again.into()])
            }
            Some(Ok(plan)) => self.preview(env, plan),
        };
        column![result, body].spacing(16).into()
    }
}

impl Clean {
    fn take(&self) -> Option<Report> {
        self.done
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
    }

    fn preview<'a>(&'a self, env: &'a Env, plan: &'a Plan) -> Element<'a, Message> {
        let ui = &env.ui;
        let busy = env.tasks.active() > 0;
        let banner = busy
            .then(|| feedback::banner(ui, Kind::Warning, words::busy(), words::busy_text(), None));
        let total = plan.total();
        let summary = column![
            ui.muted(words::can_be_freed()),
            ui.heading(size(total), 32.0),
            ui.small(words::preview())
        ]
        .spacing(4);
        let remove = text_button(ui, words::remove(&size(total)))
            .icon(Icon::Broom)
            .primary()
            .on_press_maybe((!busy && !plan.items.is_empty()).then_some(Message::AskRemove));
        let top = card(
            ui,
            row![summary, space().width(Fill), remove].align_y(Center),
        );
        let versions = check(
            ui,
            words::also_versions(&size(plan.versions)),
            self.versions,
            Message::Versions,
        );
        let largest = plan.categories().iter().map(|c| c.2).max().unwrap_or(0);
        let categories = plan.categories().into_iter().map(|(id, count, bytes)| {
            let open = self.open.contains(&id);
            let arrow = if open {
                Icon::ChevronDown
            } else {
                Icon::ChevronRight
            };
            let share = bytes as f32 / largest.max(1) as f32;
            let head = row![
                crate::gui::widgets::icon(arrow, 16.0, ui.c.text_muted),
                ui.strong(words::category(id)),
                ui.small(words::items(count)),
                space().width(Fill),
                container(feedback::progress(ui, Some(share), 4.0)).width(160),
                container(ui.text(size(bytes))).align_right(96)
            ]
            .spacing(10)
            .align_y(Center);
            let head = surface(
                ui,
                container(head).padding([8, 8]),
                None,
                ui.size.radius,
                Some(Message::Open(id)),
            );
            let items = open.then(|| {
                let shown = plan.items.iter().filter(|i| i.category == id).take(LISTED);
                let lines = shown.map(|i| {
                    row![
                        ui.small(i.path.as_str()).font(ui.fonts.mono).width(Fill),
                        ui.small(size(i.bytes))
                    ]
                    .spacing(12)
                    .into()
                });
                let more = count
                    .checked_sub(LISTED)
                    .filter(|n| *n > 0)
                    .map(|n| ui.small(words::more(n)));
                container(column![column(lines).spacing(4), more].spacing(4))
                    .padding(iced::Padding::from([4, 8]).left(34.0))
            });
            column![head, items].into()
        });
        let would: Element<'a, Message> = if plan.items.is_empty() {
            feedback::empty(
                ui,
                block("chest"),
                words::nothing(),
                words::nothing_text(),
                vec![],
            )
        } else {
            section(ui, words::would(), None, None, list(ui, categories))
        };
        let reason = |title: &'a str, why: &'a str| -> Element<'a, Message> {
            container(column![ui.text(title), ui.small(why)])
                .padding([6, 8])
                .into()
        };
        let kept = words::kept_rows().map(|(title, why)| reason(title, why));
        let left = (!plan.refused.is_empty()).then(|| {
            let rows = plan
                .refused
                .iter()
                .map(|(id, why)| reason(words::category(id), why));
            section(ui, words::left(), None, None, list(ui, rows))
        });
        column![
            banner,
            top,
            versions,
            would,
            section(ui, words::kept(), None, None, list(ui, kept)),
            left
        ]
        .spacing(16)
        .into()
    }
}

#[cfg(test)]
impl Clean {
    pub fn show(&mut self, plan: Plan) {
        self.open = plan.items.first().map(|i| i.category).into_iter().collect();
        self.plan = Some(Ok(plan));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_removed_without_a_question() {
        let mut page = Clean::default();
        assert!(page.ask().0.is_empty());
        page.show(Plan {
            items: vec![Item {
                category: "libraries",
                path: "/l".into(),
                bytes: 1,
            }],
            ..Plan::default()
        });
        let effect = page.ask();
        assert!(matches!(&effect.0[..], [Do::Confirm(ask)] if ask.danger));
    }
}
