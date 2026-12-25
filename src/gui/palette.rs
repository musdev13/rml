//! The command palette: pages, instances, servers and actions by name.

use iced::Task;
use iced::widget::{Id, column};

use super::app::Message;
use super::pages::Env;
use super::prefs::{Backdrop, Change, Mode};
use super::route::{InstanceTab, Route, Section, ServerTab};
use super::strings::palette as words;
use super::widgets::Element;
use super::widgets::button::surface;
use super::widgets::dialog::Dialog;
use super::widgets::input::field;
use crate::shared::text::sanitize;

const FIELD: &str = "palette";
/// Entries shown at once.
const SHOWN: usize = 10;

#[derive(Clone, Debug)]
pub enum Pick {
    Go(Route),
    Set(Change),
}

#[derive(Default)]
pub struct Palette {
    query: String,
    selected: usize,
    /// Of instances and servers, read when it opens.
    found: Vec<(String, &'static str, Route)>,
}

/// Reads the instances and servers; to be called when it opens.
pub fn open(env: &Env) -> Task<Message> {
    let focus = iced::widget::operation::focus(Id::new(FIELD));
    let instances = env.instances();
    let tested = env.fixed.is_some();
    let read = Task::future(async move {
        let found = tokio::task::spawn_blocking(move || {
            let mut found = Vec::new();
            let names = instances().and_then(|i| i.names().map_err(crate::shared::error));
            for name in names.unwrap_or_default() {
                let route = Route::Instance {
                    name: name.clone(),
                    tab: InstanceTab::Overview,
                };
                found.push((name, words::INSTANCE, route));
            }
            if !tested && let Ok(servers) = rmlib::extra::server::Servers::load() {
                for name in servers.names().unwrap_or_default() {
                    let route = Route::Server {
                        name: name.clone(),
                        tab: ServerTab::Console,
                    };
                    found.push((name, words::SERVER, route));
                }
            }
            found
        });
        Message::PaletteFound(found.await.unwrap_or_default())
    });
    Task::batch([focus, read])
}

impl Palette {
    pub fn typed(&mut self, query: String) {
        self.query = query;
        self.selected = 0;
    }

    pub fn found(&mut self, found: Vec<(String, &'static str, Route)>) {
        self.found = found;
    }

    pub fn step(&mut self, down: bool, env: &Env) {
        let last = self.entries(env).len().saturating_sub(1);
        self.selected = if down {
            (self.selected + 1).min(last)
        } else {
            self.selected.saturating_sub(1)
        };
    }

    /// What Enter does.
    pub fn chosen(&self, env: &Env) -> Option<Pick> {
        let mut entries = self.entries(env);
        (self.selected < entries.len()).then(|| entries.swap_remove(self.selected).2)
    }

    /// The name, the kind and what it does of each entry that fits.
    fn entries(&self, env: &Env) -> Vec<(String, &'static str, Pick)> {
        let go = |name: &str, kind, route| (name.to_string(), kind, Pick::Go(route));
        let mut all: Vec<_> = Section::ALL
            .iter()
            .map(|s| go(s.title(), words::PAGE, Route::Section(*s)))
            .collect();
        for (name, kind, route) in &self.found {
            all.push(go(&sanitize(name), kind, route.clone()));
        }
        all.push(go(words::NEW_INSTANCE, words::ACTION, Route::InstanceNew));
        all.push(go(words::IMPORT, words::ACTION, Route::InstanceImport));
        all.push(go(words::NEW_SERVER, words::ACTION, Route::ServerNew));
        let mode = if env.ui.dark {
            (words::LIGHT, Mode::Light)
        } else {
            (words::DARK, Mode::Dark)
        };
        let effect = if env.prefs.effect == Backdrop::Off {
            (words::EFFECTS_ON, Backdrop::Stars)
        } else {
            (words::EFFECTS_OFF, Backdrop::Off)
        };
        all.push((
            mode.0.into(),
            words::ACTION,
            Pick::Set(Change::Mode(mode.1)),
        ));
        let effects = Pick::Set(Change::Effect(effect.1));
        all.push((effect.0.into(), words::ACTION, effects));
        let query = self.query.to_lowercase();
        all.retain(|(name, kind, _)| {
            let text = format!("{name} {kind}").to_lowercase();
            query.split_whitespace().all(|word| text.contains(word))
        });
        all
    }

    pub fn dialog<'a>(&'a self, env: &'a Env) -> Dialog<'a, Message> {
        let ui = &env.ui;
        let input = field(
            ui,
            FIELD,
            words::PLACEHOLDER,
            &self.query,
            false,
            Message::PaletteTyped,
        )
        .on_submit(Message::PaletteChosen);
        let entries = self.entries(env);
        // The chosen one stays in view
        let first = self.selected.saturating_sub(SHOWN - 1);
        let rows = entries.into_iter().enumerate().skip(first).take(SHOWN);
        let rows = rows.map(|(at, (name, kind, pick))| -> Element<'a, Message> {
            let content = iced::widget::row![
                iced::widget::container(ui.text(name)).width(iced::Fill),
                ui.small(kind)
            ]
            .padding([6, 8]);
            let ground = (at == self.selected).then_some(ui.c.select_soft);
            let press = Some(Message::PalettePicked(pick));
            surface(ui, content, ground, ui.size.radius_small(), press).into()
        });
        Dialog {
            title: words::TITLE.into(),
            body: column![input, column(rows)].spacing(8).into(),
            buttons: Vec::new(),
            close: Message::PaletteClosed,
            drawer: false,
        }
    }
}
