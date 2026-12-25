//! The logs and crash reports of an instance or folder, and why the game stopped.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use iced::keyboard::Key;
use iced::widget::{Id, column, container, row, space};
use iced::{Center, Fill};
use rmlib::extra::instances::crash::{CrashContext, inspect, inspect_file, mask};

use super::{Env, Header, Page, blocking};
use crate::gui::effect::{Do, Effect};
use crate::gui::icons::Icon;
use crate::gui::images::block;
use crate::gui::route::{Route, Section};
use crate::gui::strings::path as paths;
use crate::gui::strings::{self, logs as words};
use crate::gui::widgets::Element;
use crate::gui::widgets::button::{icon_button, text_button};
use crate::gui::widgets::console::{self, Log, Position, console_marked};
use crate::gui::widgets::data::badge;
use crate::gui::widgets::dialog::Dialog;
use crate::gui::widgets::feedback;
use crate::gui::widgets::forms::{card, check, command};
use crate::gui::widgets::input::{field, labelled, search, select, tabs};
use crate::gui::widgets::menu::{Item, menu};
use crate::gui::widgets::path::Act;
use crate::gui::widgets::popup::{Place, popup};
use crate::shared::Outcome;
use crate::shared::library::{self, Target, TargetKind};
use crate::shared::logs::{LogSource, Stamp, load};
use crate::shared::text::{clean, sanitize};

const CONSOLE: &str = "logs-console";
const FIND: &str = "logs-find";
const FILE: &str = "logs-file";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Analysis,
    Launcher,
    Game,
    Report,
}

impl Tab {
    fn source(self) -> Option<LogSource> {
        match self {
            Self::Analysis => None,
            Self::Launcher => Some(LogSource::Launcher),
            Self::Game => Some(LogSource::Game),
            Self::Report => Some(LogSource::Report),
        }
    }
}

/// An instance or folder whose logs can be read.
#[derive(Clone, Debug)]
pub struct Choice(pub Arc<Target>);

impl PartialEq for Choice {
    fn eq(&self, other: &Self) -> bool {
        self.0.kind == other.0.kind && self.0.dir == other.0.dir
    }
}

impl std::fmt::Display for Choice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&sanitize(&self.0.name))
    }
}

/// One cause, safe to show.
#[derive(Clone, Debug, Default)]
pub struct Cause {
    pub title: String,
    pub confidence: &'static str,
    pub summary: String,
    pub evidence: String,
    pub mods: String,
    pub fix: String,
    pub command: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct Verdict {
    pub read: Vec<String>,
    pub unknown: bool,
    pub exceptions: Vec<String>,
    pub suspects: String,
    pub causes: Vec<Cause>,
}

/// Without tokens, user names and control characters.
fn hidden(text: &str) -> String {
    clean(&mask(text))
}

/// Why the game of `target` stopped, or what `file` alone says.
fn analyse(target: &Target, file: Option<&Path>) -> Outcome<Verdict> {
    let mut context = CrashContext::default();
    if target.kind == TargetKind::Instance {
        context.instance = Some(target.name.clone());
    }
    context.minecraft.clone_from(&target.version);
    context.loader = target.loader.map(str::to_string);
    context.game_dir = Some(target.dir.clone());
    let report = match file {
        Some(file) => inspect_file(file, &context),
        None => inspect(&target.dir, &context),
    };
    let report = report.map_err(|e| hidden(&e.to_string()))?;
    let analysis = report.analysis;
    let unknown = analysis.is_unknown();
    Ok(Verdict {
        read: report
            .sources
            .iter()
            .map(|p| hidden(&p.to_string_lossy()))
            .collect(),
        unknown,
        exceptions: analysis.exceptions.iter().map(|e| hidden(e)).collect(),
        suspects: hidden(&analysis.suspected_mods.join(", ")),
        causes: analysis
            .findings
            .iter()
            .map(|f| Cause {
                title: hidden(f.cause.title()),
                confidence: f.confidence.as_str(),
                summary: hidden(&f.summary),
                evidence: hidden(&f.evidence),
                mods: hidden(&f.mods.join(", ")),
                fix: hidden(&f.fix),
                command: f.command.as_deref().map(hidden),
            })
            .collect(),
    })
}

#[derive(Default)]
pub struct Logs {
    places: Vec<Choice>,
    chosen: Option<Choice>,
    tab: Tab,
    loaded: bool,
    error: Option<String>,
    /// Of what is shown: answers for something else are dropped.
    asked: u64,
    log: Log,
    stamp: Option<Stamp>,
    /// Whether a read of the log is under way.
    reading: bool,
    position: Position,
    follow: bool,
    find: String,
    /// Numbers of the lines that have what is searched.
    matches: Vec<usize>,
    at: usize,
    verdict: Option<Outcome<Verdict>>,
    /// The file that was analysed instead of the last run.
    file: Option<PathBuf>,
    /// The path typed in the dialog.
    asking: Option<String>,
    menu: bool,
    started: bool,
}

#[derive(Clone, Debug)]
pub enum Message {
    Places(Outcome<Vec<Arc<Target>>>),
    Choose(Choice),
    Tab(Tab),
    Read(u64, Outcome<Option<(Vec<String>, Option<Stamp>)>>),
    Analysed(u64, Outcome<Verdict>),
    Reload,
    Tick,
    Scrolled(Position),
    Follow(bool),
    Find(String),
    Next,
    Previous,
    Menu(bool),
    AskFile,
    File(String),
    AnalyseFile,
    Close,
    Copy,
    CopyText(String),
    OpenFolder,
    CopyFolder,
}

impl Logs {
    /// Reads what the tab shows, from the start.
    fn show_tab(&mut self) -> Effect<Message> {
        self.asked += 1;
        (self.log, self.stamp, self.error) = (Log::default(), None, None);
        (self.matches, self.at, self.verdict) = (Vec::new(), 0, None);
        self.position = Position::default();
        (self.reading, self.loaded) = (false, false);
        self.read()
    }

    fn read(&mut self) -> Effect<Message> {
        let Some(target) = self.chosen.as_ref().map(|p| Arc::clone(&p.0)) else {
            return Effect::none();
        };
        let asked = self.asked;
        match self.tab.source() {
            None => {
                let file = self.file.clone();
                blocking(
                    move || analyse(&target, file.as_deref()),
                    move |r| Message::Analysed(asked, r),
                )
            }
            Some(source) => {
                self.reading = true;
                let known = self.stamp;
                blocking(
                    move || {
                        let read = load(&target.dir, source, known)?;
                        Ok(read
                            .map(|(lines, stamp)| (lines.iter().map(|l| mask(l)).collect(), stamp)))
                    },
                    move |r| Message::Read(asked, r),
                )
            }
        }
    }

    fn matching(&mut self) {
        let find = self.find.to_lowercase();
        self.matches = if find.is_empty() {
            Vec::new()
        } else {
            let lines = self.log.lines().enumerate();
            let with = lines.filter(|(_, l)| l.text.to_lowercase().contains(&find));
            with.map(|(n, _)| n).collect()
        };
        self.at = self.at.min(self.matches.len().saturating_sub(1));
    }

    fn width(env: &Env) -> f32 {
        env.ui.page_width()
    }

    /// Scrolls to the match the search is at.
    fn go_to_match(&mut self, env: &Env) -> Effect<Message> {
        let Some(&line) = self.matches.get(self.at) else {
            return Effect::none();
        };
        self.follow = false;
        let y = console::offset_of(&env.ui, &self.log, line, Self::width(env));
        Do::Run(console::to(CONSOLE, (y - 40.0).max(0.0))).into()
    }

    fn copied(&self) -> String {
        if self.tab != Tab::Analysis {
            let lines: Vec<&str> = self.log.lines().map(|l| l.text.as_str()).collect();
            return lines.join("\n");
        }
        let Some(Ok(verdict)) = &self.verdict else {
            return String::new();
        };
        let causes = verdict.causes.iter().map(|c| {
            format!(
                "{} ({})\n{}\n{}: {}\n{}: {}",
                c.title,
                words::confidence(c.confidence),
                c.summary,
                words::evidence(),
                c.evidence,
                words::fix(),
                c.fix
            )
        });
        let lines = verdict.exceptions.iter().cloned().chain(causes);
        lines.collect::<Vec<_>>().join("\n\n")
    }
}

impl Page for Logs {
    type Message = Message;

    fn open(&mut self, _: &Route, env: &Env) -> Effect<Message> {
        (self.menu, self.asking) = (false, None);
        if !self.started {
            (self.started, self.follow) = (true, true);
        }
        let instances = env.instances();
        let only = env.fixed.is_some();
        blocking(
            move || {
                let rows = library::rows(&instances()?, Vec::new(), only)?;
                let rows = rows.into_iter();
                let rows = rows.filter(|r| !r.broken && r.target.kind != TargetKind::Version);
                Ok(rows.map(|r| Arc::new(r.target)).collect())
            },
            Message::Places,
        )
    }

    fn update(&mut self, message: Message, env: &Env) -> Effect<Message> {
        match message {
            Message::Places(Ok(places)) => {
                self.places = places.into_iter().map(Choice).collect();
                let known = self.chosen.take();
                let known = known.filter(|k| self.places.contains(k));
                self.chosen = known.or_else(|| self.places.first().cloned());
                let effect = self.show_tab();
                self.loaded = self.chosen.is_none();
                return effect;
            }
            Message::Places(Err(e)) => (self.loaded, self.error) = (true, Some(e)),
            Message::Choose(place) => {
                (self.chosen, self.file) = (Some(place), None);
                return self.show_tab();
            }
            Message::Tab(tab) => {
                self.tab = tab;
                return self.show_tab();
            }
            Message::Read(asked, _) | Message::Analysed(asked, _) if asked != self.asked => {}
            Message::Read(_, Ok(Some((lines, stamp)))) => {
                self.log = Log::default();
                self.log.extend(lines);
                (self.stamp, self.reading, self.loaded) = (stamp, false, true);
                self.error = None;
                self.matching();
                if self.follow {
                    return Do::Run(console::to_end(CONSOLE)).into();
                }
            }
            Message::Read(_, Ok(None)) => self.reading = false,
            Message::Read(_, Err(e)) => {
                (self.reading, self.loaded, self.error) = (false, true, Some(e));
            }
            Message::Analysed(_, verdict) => {
                (self.verdict, self.loaded) = (Some(verdict), true);
            }
            Message::Reload => return self.show_tab(),
            Message::Tick => {
                if self.follow && self.loaded && !self.reading && self.tab != Tab::Analysis {
                    return self.read();
                }
            }
            Message::Scrolled(position) => self.position.moved(position),
            Message::Follow(follow) => {
                self.follow = follow;
                if follow {
                    self.position = Position::default();
                    return Do::Run(console::to_end(CONSOLE)).into();
                }
            }
            Message::Find(text) => {
                self.find = text;
                self.at = 0;
                self.matching();
                return self.go_to_match(env);
            }
            Message::Next | Message::Previous => {
                let total = self.matches.len();
                if total == 0 {
                    return Effect::none();
                }
                let by = if matches!(message, Message::Next) {
                    1
                } else {
                    total - 1
                };
                self.at = (self.at + by) % total;
                return self.go_to_match(env);
            }
            Message::Menu(open) => self.menu = open,
            Message::AskFile => {
                (self.menu, self.asking) = (false, Some(String::new()));
                return Do::Run(iced::widget::operation::focus(Id::new(FILE))).into();
            }
            Message::File(text) => self.asking = Some(text),
            Message::AnalyseFile => {
                let Some(text) = self.asking.take().filter(|t| !t.trim().is_empty()) else {
                    return Effect::none();
                };
                self.file = Some(musutils::fs::expand(text.trim()));
                self.tab = Tab::Analysis;
                return self.show_tab();
            }
            Message::Close => self.asking = None,
            Message::Copy => {
                self.menu = false;
                return Do::Run(iced::clipboard::write(self.copied())).into();
            }
            Message::CopyText(text) => return Do::Run(iced::clipboard::write(text)).into(),
            Message::CopyFolder => {
                self.menu = false;
                if let Some(place) = &self.chosen {
                    return Act::Copy(place.0.dir.join("logs")).effect();
                }
            }
            Message::OpenFolder => {
                self.menu = false;
                if let Some(place) = &self.chosen {
                    return Do::Open(place.0.dir.join("logs")).into();
                }
            }
        }
        Effect::none()
    }

    fn key(&mut self, key: &Key, env: &Env) -> Effect<Message> {
        match key.as_ref() {
            Key::Character("/") => Do::Run(iced::widget::operation::focus(Id::new(FIND))).into(),
            Key::Character("n") => self.update(Message::Next, env),
            Key::Character("N") => self.update(Message::Previous, env),
            Key::Character("f") => self.update(Message::Follow(!self.follow), env),
            Key::Character("c") => self.update(Message::Tab(Tab::Analysis), env),
            Key::Character("r" | "R") => self.update(Message::Reload, env),
            _ => Effect::none(),
        }
    }

    fn header<'a>(&'a self, env: &'a Env) -> Header<'a, Message> {
        let ui = &env.ui;
        let places = select(
            ui,
            self.places.clone(),
            self.chosen.clone(),
            Message::Choose,
        );
        let reload = icon_button(ui, Icon::Refresh, words::reload(), false, Message::Reload);
        let more = icon_button(
            ui,
            Icon::More,
            words::analyse_file(),
            false,
            Message::Menu(!self.menu),
        );
        let items = self.menu.then(|| {
            menu(
                ui,
                [
                    Item::Do(Icon::File, words::analyse_file(), Message::AskFile),
                    Item::Do(Icon::Copy, words::copy(), Message::Copy),
                    Item::Do(Icon::Folder, words::open_folder(), Message::OpenFolder),
                    Item::Do(Icon::Copy, paths::copy(), Message::CopyFolder),
                ],
            )
        });
        let names = [
            (Tab::Analysis, words::analysis(), None),
            (Tab::Launcher, words::launcher(), None),
            (Tab::Game, words::game(), None),
            (Tab::Report, words::report(), None),
        ];
        let toolbar = (self.tab != Tab::Analysis).then(|| {
            let find = search(ui, FIND, words::search(), &self.find, 288.0, Message::Find);
            let count = (!self.find.is_empty()).then(|| {
                ui.small(if self.matches.is_empty() {
                    words::no_match().to_string()
                } else {
                    words::matched(self.at + 1, self.matches.len())
                })
            });
            let arrow = |shape, label, message| icon_button(ui, shape, label, true, message);
            row![
                find,
                count,
                arrow(Icon::ChevronUp, words::previous(), Message::Previous),
                arrow(Icon::ChevronDown, words::next(), Message::Next),
                space().width(Fill),
                check(ui, words::follow(), self.follow, Message::Follow)
            ]
            .spacing(10)
            .align_y(Center)
            .into()
        });
        Header {
            subtitle: words::subtitle().into(),
            actions: vec![
                places,
                reload,
                popup(more, items, Place::End, Message::Menu(false)).into(),
            ],
            tabs: Some(tabs(ui, names, self.tab, Message::Tab)),
            toolbar,
            fill: self.tab != Tab::Analysis,
            ..Header::new(Section::Logs.title())
        }
    }

    fn view<'a>(&'a self, env: &'a Env) -> Element<'a, Message> {
        let ui = &env.ui;
        let failed = |error: &'a str| {
            let again = text_button(ui, strings::try_again())
                .icon(Icon::Refresh)
                .on_press(Message::Reload);
            feedback::failed(ui, words::failed(), error, vec![again.into()])
        };
        if let Some(error) = &self.error {
            return failed(error);
        }
        if !self.loaded {
            return feedback::loading_tiles(ui, 1, 3);
        }
        if self.chosen.is_none() {
            return feedback::empty(
                ui,
                block("chest"),
                words::none(),
                words::none_text(),
                vec![],
            );
        }
        if self.tab != Tab::Analysis {
            let at = self.matches.get(self.at);
            let at = at.and_then(|&n| self.log.lines().nth(n));
            return console_marked(
                ui,
                CONSOLE,
                &self.log,
                |_| true,
                move |line| at.is_some_and(|a| std::ptr::eq(a, line)),
                self.position,
                Self::width(env),
                Message::Scrolled,
            );
        }
        match &self.verdict {
            Some(Err(error)) => failed(error),
            Some(Ok(verdict)) => self.analysis(env, verdict),
            None => feedback::loading_tiles(ui, 1, 3),
        }
    }

    fn dialog<'a>(&'a self, env: &'a Env) -> Option<Dialog<'a, Message>> {
        let ui = &env.ui;
        let path = self.asking.as_ref()?;
        let input = field(ui, FILE, "", path, false, Message::File).on_submit(Message::AnalyseFile);
        Some(Dialog {
            title: words::analyse_file().into(),
            body: labelled(ui, words::file(), input, Some(words::file_help()), None),
            buttons: vec![
                text_button(ui, strings::cancel())
                    .on_press(Message::Close)
                    .into(),
                text_button(ui, words::analyse())
                    .primary()
                    .on_press(Message::AnalyseFile)
                    .into(),
            ],
            close: Message::Close,
            drawer: false,
        })
    }
}

impl Logs {
    fn analysis<'a>(&'a self, env: &'a Env, verdict: &'a Verdict) -> Element<'a, Message> {
        let ui = &env.ui;
        if verdict.read.is_empty() {
            return feedback::empty(ui, block("chest"), words::none(), words::never(), vec![]);
        }
        let mono = move |text: &'a str| ui.sized(text, ui.sm()).font(ui.fonts.mono);
        let read = verdict
            .read
            .iter()
            .map(|p| ui.small(format!("{}: {p}", words::read())).into());
        let mut content: Vec<Element<'a, Message>> = vec![column(read).into()];
        if verdict.unknown {
            let exceptions = verdict.exceptions.iter().map(|e| mono(e).into());
            let suspects = (!verdict.suspects.is_empty())
                .then(|| ui.muted(format!("{}: {}", words::suspects(), verdict.suspects)));
            content.push(card(
                ui,
                column![
                    ui.heading(words::unknown(), crate::gui::theme::LG),
                    ui.muted(words::unknown_text()),
                    column(exceptions).spacing(2),
                    suspects
                ]
                .spacing(8),
            ));
            if !verdict.causes.is_empty() {
                content.push(ui.strong(words::hints()).into());
            }
        }
        for cause in &verdict.causes {
            let tone = match cause.confidence {
                "high" => Some(ui.c.error),
                "medium" => Some(ui.c.warning),
                _ => None,
            };
            let head = row![
                ui.heading(cause.title.as_str(), crate::gui::theme::LG),
                badge(ui, tone, None, cause.confidence)
            ]
            .spacing(10)
            .align_y(Center);
            let part = |name: &'static str, body: Element<'a, Message>| {
                column![ui.small(name).color(ui.c.text_quiet), body].spacing(2)
            };
            content.push(card(
                ui,
                column![
                    head,
                    ui.text(cause.summary.as_str()),
                    part(words::evidence(), container(mono(&cause.evidence)).into()),
                    (!cause.mods.is_empty())
                        .then(|| part(words::mods(), ui.text(cause.mods.as_str()).into())),
                    part(words::fix(), ui.text(cause.fix.as_str()).into()),
                    cause
                        .command
                        .as_ref()
                        .map(|line| { command(ui, line.clone(), Message::CopyText(line.clone())) })
                ]
                .spacing(10),
            ));
        }
        column(content).spacing(12).into()
    }
}

#[cfg(test)]
impl Logs {
    pub fn show(&mut self, place: Target, tab: Tab, verdict: Verdict, lines: Vec<String>) {
        self.places = vec![Choice(Arc::new(place))];
        self.chosen = self.places.first().cloned();
        (self.tab, self.loaded, self.follow) = (tab, true, true);
        self.log = Log::default();
        self.log.extend(lines);
        self.verdict = Some(Ok(verdict));
    }
}
