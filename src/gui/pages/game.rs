//! A game that was started from here: how it goes, and what it prints.

use std::path::PathBuf;

use iced::widget::{Id, column, container, row, space};
use iced::{Center, Fill, Task};

use super::{Env, Header, Page};
use crate::gui::effect::{Do, Effect};
use crate::gui::games::{Game, State};
use crate::gui::icons::Icon;
use crate::gui::images::block;
use crate::gui::route::{Route, Section};
use crate::gui::strings;
use crate::gui::theme::XL;
use crate::gui::widgets::button::text_button;
use crate::gui::widgets::console::{Position, console, to_end};
use crate::gui::widgets::feedback::{self, Kind};
use crate::gui::widgets::{Element, input};
use crate::shared::images::Source;

const CONSOLE: &str = "game-log";
const FIND: &str = "find";

#[derive(Default)]
pub struct GamePage {
    key: String,
    find: String,
    position: Position,
    /// The icon of the instance.
    icon: Option<Source>,
}

#[derive(Clone, Debug)]
pub enum Message {
    Find(String),
    Scrolled(Position),
    Stop,
    Again,
    Library,
    Icon(String, PathBuf),
}

impl GamePage {
    fn game<'a>(&self, env: &'a Env) -> Option<&'a Game> {
        env.games.get(&self.key)
    }

    fn status<'a>(&'a self, env: &'a Env, game: &'a Game) -> Element<'a, Message> {
        let ui = &env.ui;
        let (color, word) = match &game.state {
            State::Preparing(_) => (ui.c.info.mark, strings::game_preparing()),
            State::Running => (ui.c.success.mark, strings::game_running()),
            State::Stopping => (ui.c.warning.mark, strings::game_stopping()),
            State::Ended(Ok(())) => (ui.c.text_quiet, strings::game_ended()),
            State::Ended(Err(_)) => (ui.c.error.mark, strings::game_failed()),
        };
        let time = game.since.map(|since| {
            let end = game.until.unwrap_or(env.now);
            let seconds = end.saturating_duration_since(since).as_secs();
            ui.heading(strings::clock(seconds), XL)
        });
        let room = ui.page_width() > 700.0;
        let leave = (game.state == State::Running && room).then(|| ui.muted(strings::game_leave()));
        let button = if game.active() {
            text_button(ui, strings::stop())
                .icon(Icon::Stop)
                .danger()
                .on_press_maybe((game.state != State::Stopping).then_some(Message::Stop))
        } else {
            text_button(ui, strings::game_again())
                .icon(Icon::Play)
                .primary()
                .on_press(Message::Again)
        };
        row![
            feedback::state(ui, color, word),
            time,
            leave,
            space().width(Fill),
            button
        ]
        .spacing(16)
        .align_y(Center)
        .into()
    }
}

impl Page for GamePage {
    type Message = Message;

    fn open(&mut self, route: &Route, env: &Env) -> Effect<Message> {
        if let Route::Game(key) = route {
            *self = Self {
                key: key.clone(),
                ..Self::default()
            };
        }
        let mut effect = Effect::from(Do::Run(to_end(CONSOLE)));
        if let Some(name) = self.key.strip_prefix("instance ") {
            let (name, key) = (name.to_string(), self.key.clone());
            let instances = env.instances();
            effect = effect.and(Do::Run(
                Task::future(async move {
                    let find = move || {
                        let file = instances().ok()?.get(&name).ok()?.dir.join("icon.png");
                        file.is_file().then_some(file)
                    };
                    tokio::task::spawn_blocking(find).await.ok().flatten()
                })
                .then(move |found| match found {
                    Some(file) => Task::done(Message::Icon(key.clone(), file)),
                    None => Task::none(),
                }),
            ));
        }
        effect
    }

    fn update(&mut self, message: Message, env: &Env) -> Effect<Message> {
        match message {
            Message::Find(text) => {
                self.find = text;
                self.position = Position::default();
                Do::Run(to_end(CONSOLE)).into()
            }
            Message::Scrolled(position) => {
                self.position.moved(position);
                Effect::none()
            }
            Message::Stop => Do::StopGame(self.key.clone()).into(),
            Message::Again => match self.game(env) {
                Some(game) => Do::Play(game.spec.clone()).into(),
                None => Effect::none(),
            },
            Message::Library => Do::Go(Route::Section(Section::Library)).into(),
            Message::Icon(key, file) if key == self.key => {
                let source = Source::File(file);
                self.icon = Some(source.clone());
                Do::Image(source).into()
            }
            Message::Icon(..) => Effect::none(),
        }
    }

    fn printed(&mut self, key: &str) -> Effect<Message> {
        if key == self.key && self.position.follows {
            Do::Run(to_end(CONSOLE)).into()
        } else {
            Effect::none()
        }
    }

    fn key(&mut self, key: &iced::keyboard::Key, _: &Env) -> Effect<Message> {
        match key.as_ref() {
            iced::keyboard::Key::Character("/") => {
                let focus: Task<Message> = iced::widget::operation::focus(Id::new(FIND));
                Do::Run(focus).into()
            }
            _ => Effect::none(),
        }
    }

    fn header<'a>(&'a self, env: &'a Env) -> Header<'a, Message> {
        let ui = &env.ui;
        let game = self.game(env);
        let library = (
            Section::Library.title().to_string(),
            Route::Section(Section::Library),
        );
        Header {
            subtitle: game.map_or_else(String::new, |g| g.spec.subtitle.clone()),
            crumbs: vec![library],
            lead: game.map(|_| {
                let own = self.icon.as_ref().and_then(|i| env.images.get(i));
                let own = own.unwrap_or_else(|| block("grass"));
                let picture = crate::gui::widgets::picture(own, 72.0);
                crate::gui::widgets::slot(ui, 72.0, picture)
            }),
            fill: true,
            ..Header::new(game.map_or(strings::launch(), |g| g.spec.title.as_str()))
        }
    }

    fn view<'a>(&'a self, env: &'a Env) -> Element<'a, Message> {
        let ui = &env.ui;
        let Some(game) = self.game(env) else {
            let button = text_button(ui, strings::to_library()).on_press(Message::Library);
            return feedback::empty(
                ui,
                block("grass"),
                strings::game_none(),
                strings::game_none_text(),
                vec![button.into()],
            );
        };
        let banner = match &game.state {
            State::Ended(Err(e)) => {
                let title = if game.since.is_some() {
                    strings::game_failed_title()
                } else {
                    strings::game_refused_title()
                };
                Some(feedback::banner(ui, Kind::Error, title, e, None))
            }
            _ => None,
        };
        let progress = match &game.state {
            State::Preparing(job) => env.tasks.get(*job).map(|task| {
                column![
                    ui.small(task.detail()),
                    feedback::progress(ui, task.share(), 8.0)
                ]
                .spacing(6)
            }),
            _ => None,
        };
        let find = input::search(
            ui,
            FIND,
            strings::game_find(),
            &self.find,
            416.0_f32.min(ui.page_width()),
            Message::Find,
        );
        let words = self.find.to_lowercase();
        let log: Element<'a, Message> = if game.log.is_empty() {
            container(ui.muted(strings::game_no_log()))
                .center(Fill)
                .into()
        } else {
            console(
                ui,
                CONSOLE,
                &game.log,
                move |line| words.is_empty() || line.text.to_lowercase().contains(&words),
                self.position,
                ui.page_width(),
                Message::Scrolled,
            )
        };
        column![banner, self.status(env, game), progress, find, log]
            .spacing(12)
            .into()
    }
}
