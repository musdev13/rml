//! How the window looks. Every choice is applied and saved at once.

use std::path::{Path, PathBuf};

use iced::widget::{column, container, row};
use iced::{Center, Fill, Task};
use serde_json::{Value, json};

use super::{Env, Header, Page};
use crate::gui::effect::{Do, Effect};
use crate::gui::icons::Icon;
use crate::gui::pick::{self, Ask, NoPicker, Picked};
use crate::gui::prefs::{
    Backdrop, Change, Density, Font, Language, LibraryView, Mode, NavPosition, Prefs,
};
use crate::gui::route::{Route, Section};
use crate::gui::strings::{self, appearance as words, path as paths};
use crate::gui::theme::derive::{Rgb, Theme};
use crate::gui::theme::files::{self, Themes};
use crate::gui::widgets::Element;
use crate::gui::widgets::button::{icon_button, text_button};
use crate::gui::widgets::data::{list, section};
use crate::gui::widgets::dialog::{self, Confirm, Dialog};
use crate::gui::widgets::feedback::Kind;
use crate::gui::widgets::forms;
use crate::gui::widgets::input::{self, Segment, segments, select, switch};
use crate::gui::widgets::path::{self, Act};
use crate::shared::text::{clean, sanitize};
use crate::shared::{Outcome, error};

const FIELD: &str = "appearance-file";

/// A theme that is edited: a copy that is not saved yet, or one of the user.
pub struct Editor {
    name: String,
    /// The name it was opened with.
    old: String,
    path: Option<PathBuf>,
    base: Value,
    /// Whether of the roles (`None`) or of one mode, the key, what is typed.
    colors: Vec<(Option<bool>, &'static str, String)>,
}

impl Editor {
    fn new(theme: &Theme, base: &Value, path: Option<PathBuf>, name: String) -> Self {
        let mut colors: Vec<_> = theme
            .role_colors()
            .into_iter()
            .map(|(key, color)| (None, key, color))
            .collect();
        for dark in [true, false] {
            let own = theme.gui_colors(dark).into_iter();
            colors.extend(own.map(|(key, color)| (Some(dark), key, color)));
        }
        Self {
            name,
            old: theme.name.clone(),
            path,
            base: base.clone(),
            colors,
        }
    }

    /// The file as it would be, without the colours that are not ones.
    fn value(&self) -> Value {
        let mut value = self.base.clone();
        if !value.is_object() {
            value = json!({});
        }
        value["name"] = json!(self.name);
        if let Some(object) = value.as_object_mut() {
            object.remove("color");
        }
        if !value["roles"].is_object() {
            value["roles"] = json!({});
        }
        for (mode, key, color) in &self.colors {
            let color = color.trim();
            let good = Rgb::parse(color).is_some();
            let Some(dark) = mode else {
                if good {
                    value["roles"][*key] = json!(color);
                }
                continue;
            };
            let mode = if *dark { "dark" } else { "light" };
            if good {
                value["gui"][mode][*key] = json!(color);
            } else if color.is_empty()
                && let Some(object) = value["gui"][mode].as_object_mut()
            {
                object.remove(*key);
            }
        }
        value
    }

    fn wrong(mode: Option<bool>, color: &str) -> bool {
        // What a mode does not say is derived
        let empty = mode.is_some() && color.trim().is_empty();
        !empty && Rgb::parse(color.trim()).is_none()
    }

    fn preview(&self) -> Effect<Message> {
        let theme = Theme::parse(&self.value(), &self.name);
        Do::Preview(theme.map(Box::new)).into()
    }
}

/// What a file is asked for.
/// Whether something is shown, and what changes that.
type Shown = (bool, Box<dyn Fn(bool) -> Change>);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum File {
    Picture,
    ImportTheme,
    ExportTheme(String),
    Import,
    Export,
}

fn picker(file: &File) -> Ask {
    let json = (paths::json(), &["json"][..]);
    match file {
        File::Picture => Ask::file(words::choose_picture())
            .filter((paths::images(), &["png", "jpg", "jpeg", "webp", "gif"])),
        File::ImportTheme => Ask::file(words::import_theme()).filter(json),
        File::ExportTheme(name) => {
            let name = format!("{}.json", name.replace(['/', '\\'], "-"));
            Ask::save(words::export_theme(), name).filter(json)
        }
        File::Import => Ask::file(words::import()).filter(json),
        File::Export => Ask::save(words::export(), "gui.json").filter(json),
    }
}

#[derive(Default)]
pub struct Appearance {
    /// What the dialog is for, and what is typed in it.
    file: Option<(File, String)>,
    wrong: Option<&'static str>,
    editor: Option<Editor>,
}

#[derive(Clone, Debug)]
pub enum Message {
    Set(Change),
    Ask(File),
    Picked(File, Picked),
    Path(Act),
    Typed(String),
    Submit,
    Close,
    /// The theme files were read again after something was done with them.
    Themes(Outcome<String>, Box<Themes>),
    /// The editor was saved; whether it is the theme in use.
    Saved(Outcome<String>, bool, Box<Themes>),
    Imported(Outcome<Box<Prefs>>),
    Exported(Outcome<String>),
    AskReset,
    Reset,
    /// Opens the editor; with `true` on a copy.
    Edit(String, bool),
    Name(String),
    Color(usize, String),
    Save,
    Discard,
    AskDelete(String),
    Delete(PathBuf),
}

async fn background<T: Send + 'static>(
    work: impl FnOnce() -> Outcome<T> + Send + 'static,
) -> Outcome<T> {
    let done = tokio::task::spawn_blocking(work).await;
    done.unwrap_or_else(|_| Err(strings::internal_error().into()))
}

/// Does something with the theme files and reads them again.
fn themes(
    env: &Env,
    work: impl FnOnce(PathBuf) -> Outcome<String> + Send + 'static,
) -> Effect<Message> {
    let dir = env.dir.join("themes");
    Do::Run(Task::future(async move {
        let done = tokio::task::spawn_blocking(move || {
            let done = work(dir.clone()).map_err(|e| clean(&e));
            (done, Themes::load(&dir))
        });
        match done.await {
            Ok((done, all)) => Message::Themes(done, Box::new(all)),
            Err(_) => Message::Exported(Err(strings::internal_error().into())),
        }
    }))
    .into()
}

/// Takes the preferences of `source`, or the defaults.
fn replace(env: &Env, source: Option<PathBuf>) -> Effect<Message> {
    let store = env.store.clone();
    Do::Run(Task::future(async move {
        let read = background(move || store.replace(source.as_deref()));
        Message::Imported(read.await.map(Box::new).map_err(|e| clean(&e)))
    }))
    .into()
}

/// `list` with the one at `at` one place up or down.
fn moved<T: Clone>(list: &[T], at: usize, up: bool) -> Vec<T> {
    let mut list = list.to_vec();
    let to = if up { at.wrapping_sub(1) } else { at + 1 };
    if to < list.len() {
        list.swap(at, to);
    }
    list
}

/// `list` with or without `one`.
fn toggled<T: Clone + PartialEq>(list: &[T], one: T, with: bool) -> Vec<T> {
    let mut list: Vec<T> = list.iter().filter(|x| **x != one).cloned().collect();
    if with {
        list.push(one);
    }
    list
}

/// Choices next to each other, by their words.
fn choice<'a, T: Copy + PartialEq + 'a>(
    env: &'a Env,
    all: &[T],
    chosen: T,
    word: fn(T) -> &'static str,
    change: fn(T) -> Change,
) -> Element<'a, Message> {
    let choices: Vec<_> = all
        .iter()
        .map(|one| (*one, Segment::Word(word(*one))))
        .collect();
    segments(&env.ui, choices, chosen, move |one| {
        Message::Set(change(one))
    })
}

/// A line of an ordered list: up, down, the name and whether it is shown.
fn ordered<'a>(
    env: &'a Env,
    name: &'a str,
    at: usize,
    len: usize,
    order: impl Fn(bool) -> Change,
    shown: Option<Shown>,
) -> Element<'a, Message> {
    let ui = &env.ui;
    let arrow = |shape, label, up: bool, can: bool| -> Element<'a, Message> {
        if can {
            icon_button(ui, shape, label, true, Message::Set(order(up)))
        } else {
            iced::widget::space().width(ui.size.control_small).into()
        }
    };
    let shown = shown.map(|(on, change)| {
        let word = if on { words::shown() } else { words::hidden() };
        switch(ui, word, on, move |on| Message::Set(change(on)))
    });
    row![
        arrow(Icon::ArrowUp, words::up(), true, at > 0),
        arrow(Icon::ArrowDown, words::down(), false, at + 1 < len),
        container(ui.text(name)).width(Fill),
        shown
    ]
    .spacing(8)
    .padding([ui.size.row_y / 2.0, 0.0])
    .align_y(Center)
    .into()
}

impl Appearance {
    fn theme<'a>(&'a self, env: &'a Env) -> Element<'a, Message> {
        let ui = &env.ui;
        let prefs = &env.prefs;
        let rows = env.themes.entries().map(|(theme, _, path)| {
            let name = theme.name.as_str();
            let tokens = theme.tokens(ui.dark);
            let dots = [tokens.bg, tokens.surface, tokens.accent, tokens.tab].map(|c| {
                let [r, g, b] = c.0;
                let color = iced::Color::from_rgb8(r, g, b);
                let line = ui.c.line;
                container(iced::widget::space().width(14).height(14))
                    .style(move |_| container::Style {
                        background: Some(color.into()),
                        border: crate::gui::widgets::border(line, 3.0),
                        ..container::Style::default()
                    })
                    .into()
            });
            let on = prefs.theme.eq_ignore_ascii_case(name);
            let button = text_button(
                ui,
                if on {
                    words::in_use()
                } else {
                    words::use_word()
                },
            )
            .small()
            .on_press_maybe((!on).then(|| Message::Set(Change::Theme(name.to_string()))));
            let export = icon_button(
                ui,
                Icon::Export,
                words::export_theme(),
                true,
                Message::Ask(File::ExportTheme(name.to_string())),
            );
            let tool = |shape, label, message| icon_button(ui, shape, label, true, message);
            let edit = path.map(|_| {
                tool(
                    Icon::Edit,
                    words::edit(),
                    Message::Edit(name.to_string(), false),
                )
            });
            let copy = tool(
                Icon::Copy,
                words::copy(),
                Message::Edit(name.to_string(), true),
            );
            let delete = path.map(|_| {
                tool(
                    Icon::Trash,
                    words::delete(),
                    Message::AskDelete(name.to_string()),
                )
            });
            row![
                row(dots).spacing(3),
                container(ui.strong(name)).width(Fill),
                button,
                edit,
                copy,
                delete,
                export,
                path.map(|file| path::small(ui, Act::Show(file.to_path_buf()), Message::Path))
            ]
            .spacing(12)
            .padding([ui.size.row_y / 2.0, 0.0])
            .align_y(Center)
            .into()
        });
        let create = text_button(ui, words::new_theme())
            .icon(Icon::Plus)
            .small()
            .on_press(Message::Edit(
                env.themes.named(&prefs.theme).name.clone(),
                true,
            ));
        let import = text_button(ui, words::import_theme())
            .icon(Icon::Import)
            .small()
            .on_press(Message::Ask(File::ImportTheme));
        let mode = choice(
            env,
            Mode::ALL,
            prefs.mode,
            |m| match m {
                Mode::Dark => words::dark(),
                Mode::Light => words::light(),
                Mode::System => words::system(),
            },
            Change::Mode,
        );
        column![
            forms::setting(ui, words::mode(), words::mode_about(), mode, None),
            section(
                ui,
                words::theme(),
                None,
                Some(
                    row![
                        create,
                        import,
                        path::folder(ui, &env.dir.join("themes"), Message::Path)
                    ]
                    .spacing(8)
                    .wrap()
                    .into()
                ),
                list(ui, rows)
            ),
            self.editor.as_ref().map(|editor| self.editing(env, editor)),
        ]
        .spacing(16)
        .into()
    }

    fn editing<'a>(&'a self, env: &'a Env, editor: &'a Editor) -> Element<'a, Message> {
        let ui = &env.ui;
        let name = input::field(ui, "theme-name", "", &editor.name, false, Message::Name);
        let fields = |mode: Option<bool>| {
            let colors = editor.colors.iter().enumerate();
            let fields = colors
                .filter(|c| c.1.0 == mode)
                .map(|(at, (_, key, color))| {
                    let shown = Rgb::parse(color.trim())
                        .map(|Rgb([r, g, b])| iced::Color::from_rgb8(r, g, b));
                    let line = ui.c.line;
                    let swatch =
                        container(iced::widget::space().width(20).height(20)).style(move |_| {
                            container::Style {
                                background: shown.map(Into::into),
                                border: crate::gui::widgets::border(line, 3.0),
                                ..container::Style::default()
                            }
                        });
                    let hint = if mode.is_some() { words::derived() } else { "" };
                    let wrong = Editor::wrong(mode, color);
                    let field =
                        input::field(ui, "", hint, color, wrong, move |t| Message::Color(at, t));
                    let label = container(ui.small(key.replace('_', " "))).width(120);
                    row![label, swatch, container(field).width(110)]
                        .spacing(8)
                        .align_y(Center)
                        .into()
                });
            row(fields.collect::<Vec<Element<'a, Message>>>())
                .spacing(12)
                .wrap()
        };
        let buttons = row![
            text_button(ui, words::save_theme())
                .icon(Icon::Save)
                .primary()
                .on_press(Message::Save),
            text_button(ui, words::discard()).on_press(Message::Discard),
        ]
        .spacing(8);
        forms::card(
            ui,
            column![
                input::labelled(ui, words::name(), name, None, None),
                ui.strong(words::roles()),
                fields(None),
                ui.strong(if ui.dark {
                    words::dark_colors()
                } else {
                    words::light_colors()
                }),
                fields(Some(ui.dark)),
                buttons,
            ]
            .spacing(12),
        )
    }

    fn background<'a>(&'a self, env: &'a Env) -> Element<'a, Message> {
        let ui = &env.ui;
        let prefs = &env.prefs;
        let effect = choice(
            env,
            Backdrop::ALL,
            prefs.effect,
            |e| match e {
                Backdrop::Off => words::off(),
                Backdrop::Stars => words::stars(),
                Backdrop::EnderRain => words::ender_rain(),
                Backdrop::Fireflies => words::fireflies(),
                Backdrop::Snow => words::snow(),
            },
            Change::Effect,
        );
        let calm = switch(ui, words::less_motion(), prefs.reduced_motion, |on| {
            Message::Set(Change::ReducedMotion(on))
        });
        let choose = text_button(ui, words::choose_picture())
            .icon(Icon::Image)
            .on_press(Message::Ask(File::Picture));
        let remove = (!prefs.picture.is_empty()).then(|| {
            text_button(ui, words::remove_picture())
                .ghost()
                .on_press(Message::Set(Change::Picture(String::new())))
        });
        let picture = column![
            row![
                choose,
                remove,
                (!prefs.picture.is_empty()).then(|| {
                    let file = musutils::fs::expand(&prefs.picture);
                    path::small(ui, Act::Show(file), Message::Path)
                })
            ]
            .spacing(8),
            (!prefs.picture.is_empty()).then(|| ui.small(sanitize(&prefs.picture)))
        ]
        .spacing(4);
        let percent = (prefs.dim * 100.0).round() as u32;
        let dim = forms::range(ui, 40, 95, percent, format!("{percent} %"), |v| {
            Message::Set(Change::Dim(v as f32 / 100.0))
        });
        forms::settings(
            ui,
            vec![
                forms::setting(ui, words::effect(), words::effect_about(), effect, None),
                forms::setting(ui, words::motion(), words::motion_about(), calm, None),
                forms::setting(ui, words::picture(), words::picture_about(), picture, None),
                forms::setting(ui, words::dim(), words::dim_about(), dim, None),
            ],
        )
    }

    fn shape<'a>(&'a self, env: &'a Env) -> Element<'a, Message> {
        let ui = &env.ui;
        let prefs = &env.prefs;
        let fonts: Vec<&'static str> = Font::ALL.iter().map(|f| words::font(*f)).collect();
        let font = select(ui, fonts, Some(words::font(prefs.font)), |word| {
            let found = Font::ALL.iter().find(|f| words::font(**f) == word);
            Message::Set(Change::Font(found.copied().unwrap_or(Font::Inter)))
        });
        let language = |of: Language| match of {
            Language::System => words::language_system(),
            // As those who read it call it
            Language::English => "English",
            Language::Ukrainian => "Українська",
            Language::Russian => "Русский",
        };
        let all: Vec<&'static str> = Language::ALL.iter().map(|l| language(*l)).collect();
        let tongue = select(ui, all, Some(language(prefs.language)), move |word| {
            let found = Language::ALL.iter().find(|l| language(**l) == word);
            Message::Set(Change::Language(found.copied().unwrap_or(Language::System)))
        });
        let density = choice(
            env,
            Density::ALL,
            prefs.density,
            |d| match d {
                Density::Compact => words::compact(),
                Density::Cozy => words::cozy(),
                Density::Comfortable => words::comfortable(),
            },
            Change::Density,
        );
        // Steps, not a slider: the window would move under the pointer
        let scales = [85, 90, 100, 110, 120, 130];
        let percent = (prefs.scale * 100.0).round() as u32;
        let choices: Vec<String> = scales.iter().map(|s| format!("{s} %")).collect();
        let scale = select(ui, choices, Some(format!("{percent} %")), |word| {
            let value: f32 = word.trim_end_matches(" %").parse().unwrap_or(100.0);
            Message::Set(Change::Scale(value / 100.0))
        });
        let radius = prefs.radius.round() as u32;
        let corners = forms::range(ui, 0, 16, radius, format!("{radius} px"), |v| {
            Message::Set(Change::Radius(v as f32))
        });
        forms::settings(
            ui,
            vec![
                forms::setting(ui, words::language(), words::language_text(), tongue, None),
                forms::setting(ui, words::font_word(), words::font_about(), font, None),
                forms::setting(ui, words::scale(), words::scale_about(), scale, None),
                forms::setting(ui, words::density(), words::density_about(), density, None),
                forms::setting(ui, words::corners(), words::corners_about(), corners, None),
            ],
        )
    }

    fn navigation<'a>(&'a self, env: &'a Env) -> Element<'a, Message> {
        let ui = &env.ui;
        let prefs = &env.prefs;
        let position = choice(
            env,
            NavPosition::ALL,
            prefs.nav_position,
            |p| match p {
                NavPosition::Left => words::left(),
                NavPosition::Top => words::top(),
                NavPosition::Icons => words::icons(),
            },
            Change::NavPosition,
        );
        let len = prefs.nav_order.len();
        let rows = prefs.nav_order.iter().enumerate().map(|(at, &one)| {
            let hidden = prefs.nav_hidden.clone();
            let on = !hidden.contains(&one);
            let shown: Option<Shown> = (one != Section::Settings).then(|| {
                let change = move |on: bool| Change::NavHidden(toggled(&hidden, one, !on));
                (on, Box::new(change) as Box<dyn Fn(bool) -> Change>)
            });
            let order = |up| Change::NavOrder(moved(&prefs.nav_order, at, up));
            ordered(env, one.title(), at, len, order, shown)
        });
        column![
            forms::setting(
                ui,
                words::position(),
                words::position_about(),
                position,
                None
            ),
            section(ui, words::sections(), None, None, list(ui, rows)),
        ]
        .spacing(16)
        .into()
    }

    fn home<'a>(&'a self, env: &'a Env) -> Element<'a, Message> {
        let ui = &env.ui;
        let prefs = &env.prefs;
        let len = prefs.home_order.len();
        let rows = prefs.home_order.iter().enumerate().map(|(at, &one)| {
            let hidden = prefs.home_hidden.clone();
            let on = !hidden.contains(&one);
            let change = move |on: bool| Change::HomeHidden(toggled(&hidden, one, !on));
            let order = |up| Change::HomeOrder(moved(&prefs.home_order, at, up));
            let shown = Some((on, Box::new(change) as Box<dyn Fn(bool) -> Change>));
            ordered(env, words::block(one), at, len, order, shown)
        });
        let view = choice(
            env,
            LibraryView::ALL,
            prefs.library_view,
            |v| match v {
                LibraryView::Grid => words::grid(),
                LibraryView::List => words::list(),
            },
            Change::LibraryView,
        );
        column![
            section(ui, words::blocks(), None, None, list(ui, rows)),
            forms::setting(ui, words::library(), words::library_about(), view, None),
        ]
        .spacing(16)
        .into()
    }
}

impl Page for Appearance {
    type Message = Message;

    fn open(&mut self, _: &Route, env: &Env) -> Effect<Message> {
        (self.file, self.wrong, self.editor) = (None, None, None);
        // Files may have changed; tests read none of the user
        if env.fixed.is_some() {
            return Effect::none();
        }
        themes(env, |_| Ok(String::new()))
    }

    fn update(&mut self, message: Message, env: &Env) -> Effect<Message> {
        match message {
            Message::Set(change) => return Do::Set(change).into(),
            Message::Edit(name, copy) => {
                let found = env.themes.entries().find(|e| e.0.name == name);
                let Some((theme, value, path)) = found else {
                    return Effect::none();
                };
                let (path, name) = if copy {
                    (None, words::copy_of(&name))
                } else {
                    (path.map(Path::to_path_buf), name)
                };
                let editor = Editor::new(theme, value, path, name);
                let effect = editor.preview();
                self.editor = Some(editor);
                return effect;
            }
            Message::Name(text) => {
                if let Some(editor) = &mut self.editor {
                    editor.name = text;
                }
            }
            Message::Color(at, text) => {
                if let Some(editor) = &mut self.editor {
                    if let Some(color) = editor.colors.get_mut(at) {
                        color.2 = text;
                    }
                    return editor.preview();
                }
            }
            Message::Discard => {
                self.editor = None;
                return Do::Preview(None).into();
            }
            Message::Save => {
                let Some(editor) = &self.editor else {
                    return Effect::none();
                };
                if editor.colors.iter().any(|c| Editor::wrong(c.0, &c.2)) {
                    return Effect::toast(Kind::Warning, words::bad_color());
                }
                let (name, path, value) =
                    (editor.name.clone(), editor.path.clone(), editor.value());
                let used = path.is_some() && env.prefs.theme.eq_ignore_ascii_case(&editor.old);
                let dir = env.dir.join("themes");
                return Do::Run(Task::future(async move {
                    let done = tokio::task::spawn_blocking(move || {
                        let done = match &path {
                            Some(path) => files::save(&dir, path, &name, value),
                            None => files::create(&dir, &name, value),
                        };
                        (done.map_err(|e| clean(&e)), Themes::load(&dir))
                    });
                    match done.await {
                        Ok((done, all)) => Message::Saved(done, used, Box::new(all)),
                        Err(_) => Message::Exported(Err(strings::internal_error().into())),
                    }
                }))
                .into();
            }
            // What was typed stays for another try
            Message::Saved(Err(e), ..) => return Effect::toast(Kind::Error, e),
            Message::Saved(Ok(name), used, all) => {
                self.editor = None;
                let effect = Effect::from(Do::Themes(all)).and(Do::Preview(None));
                let effect = if used {
                    effect.and(Do::Set(Change::Theme(name)))
                } else {
                    effect
                };
                return effect.and_all(Effect::toast(Kind::Success, words::saved()));
            }
            Message::AskDelete(name) => {
                let found = env.themes.entries().find(|e| e.0.name == name);
                let Some(path) = found.and_then(|e| e.2) else {
                    return Effect::none();
                };
                return Do::Confirm(Confirm {
                    title: words::delete_title(&sanitize(&name)),
                    text: words::delete_text(&sanitize(&path.display().to_string())),
                    button: words::delete(),
                    danger: true,
                    word: None,
                    yes: Message::Delete(path.to_path_buf()),
                })
                .into();
            }
            Message::Delete(path) => {
                self.editor = None;
                let deleted = themes(env, move |_| {
                    files::delete(&path)?;
                    Ok(words::deleted().into())
                });
                return Effect::from(Do::Preview(None)).and_all(deleted);
            }
            Message::Path(act) => return act.effect(),
            Message::Ask(file) => {
                let ask = picker(&file);
                return pick::ask(env, ask, |chosen| Message::Picked(file, chosen));
            }
            Message::Picked(file, Ok(Some(path))) => {
                self.file = Some((file, path.display().to_string()));
                return self.update(Message::Submit, env);
            }
            Message::Picked(_, Ok(None)) => {}
            // Without a picker the path is typed
            Message::Picked(file, Err(NoPicker)) => {
                self.file = Some((file, String::new()));
                self.wrong = None;
                let focus = iced::widget::operation::focus(iced::widget::Id::new(FIELD));
                return Effect::from(Do::Run(focus))
                    .and_all(Effect::toast(Kind::Warning, paths::no_picker()));
            }
            Message::Typed(text) => {
                if let Some(file) = &mut self.file {
                    file.1 = text;
                    self.wrong = None;
                }
            }
            Message::Close => self.file = None,
            Message::Submit => {
                let Some((what, text)) = &self.file else {
                    return Effect::none();
                };
                let path = musutils::fs::expand(text.trim());
                if !path.is_absolute() {
                    self.wrong = Some(words::not_absolute());
                    return Effect::none();
                }
                let what = what.clone();
                let typed = text.trim().to_string();
                self.file = None;
                match what {
                    File::Picture => return Do::Set(Change::Picture(typed)).into(),
                    File::ImportTheme => {
                        return themes(env, move |dir| {
                            files::import(&dir, &path).map(|name| words::imported(&name))
                        });
                    }
                    File::ExportTheme(name) => {
                        let found = env.themes.entries().find(|e| e.0.name == name);
                        let Some(value) = found.map(|e| e.1.clone()) else {
                            return Effect::none();
                        };
                        return themes(env, move |_| {
                            files::export(&value, &path)?;
                            Ok(words::exported().into())
                        });
                    }
                    File::Import => return replace(env, Some(path)),
                    File::Export => {
                        let store = env.store.clone();
                        return Do::Run(Task::future(async move {
                            let done = background(move || {
                                store.export(&path).map_err(error)?;
                                Ok(words::exported().to_string())
                            });
                            Message::Exported(done.await)
                        }))
                        .into();
                    }
                }
            }
            Message::Themes(done, all) => {
                let effect = Effect::from(Do::Themes(all));
                return match done {
                    Ok(text) if text.is_empty() => effect,
                    Ok(text) => effect.and_all(Effect::toast(Kind::Success, text)),
                    Err(e) => effect.and_all(Effect::toast(Kind::Error, e)),
                };
            }
            Message::Imported(Ok(prefs)) => {
                return Effect::from(Do::Prefs(prefs))
                    .and_all(Effect::toast(Kind::Success, words::applied()));
            }
            Message::Imported(Err(e)) | Message::Exported(Err(e)) => {
                return Effect::toast(Kind::Error, e);
            }
            Message::Exported(Ok(text)) => return Effect::toast(Kind::Success, text),
            Message::AskReset => {
                return Do::Confirm(Confirm {
                    title: words::reset_title().into(),
                    text: words::reset_text().into(),
                    button: words::reset_button(),
                    danger: true,
                    word: None,
                    yes: Message::Reset,
                })
                .into();
            }
            Message::Reset => return replace(env, None),
        }
        Effect::none()
    }

    fn header<'a>(&'a self, _: &'a Env) -> Header<'a, Message> {
        Header {
            subtitle: words::subtitle().into(),
            ..Header::new(strings::nav_appearance())
        }
    }

    fn view<'a>(&'a self, env: &'a Env) -> Element<'a, Message> {
        let ui = &env.ui;
        let button = |label, shape, message| text_button(ui, label).icon(shape).on_press(message);
        let all = row![
            button(words::export(), Icon::Export, Message::Ask(File::Export)),
            button(words::import(), Icon::Import, Message::Ask(File::Import)),
            button(words::reset(), Icon::Undo, Message::AskReset),
        ]
        .spacing(8)
        .wrap();
        let content = column![
            self.theme(env),
            section(ui, words::background(), None, None, self.background(env)),
            section(ui, words::shape(), None, None, self.shape(env)),
            section(ui, words::navigation(), None, None, self.navigation(env)),
            section(ui, words::home(), None, None, self.home(env)),
            section(ui, words::all_preferences(), None, None, all),
        ]
        .spacing(32);
        container(content).max_width(960).into()
    }

    fn dialog<'a>(&'a self, env: &'a Env) -> Option<Dialog<'a, Message>> {
        let ui = &env.ui;
        let (what, text) = self.file.as_ref()?;
        let title = match what {
            File::Picture => words::choose_picture(),
            File::ImportTheme => words::import_theme(),
            File::ExportTheme(_) => words::export_theme(),
            File::Import => words::import(),
            File::Export => words::export(),
        };
        let help = match what {
            File::ExportTheme(_) | File::Export => words::new_file(),
            _ => words::full_path(),
        };
        let field = input::field(ui, FIELD, "", text, self.wrong.is_some(), Message::Typed);
        Some(dialog::form(
            ui,
            title,
            (words::file(), field),
            help,
            self.wrong,
            (words::ok(), Message::Submit),
            Message::Close,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::prefs::{HomeBlock, Store};

    #[test]
    fn themes_are_not_replaced_by_mistake() {
        let dir = tempfile::tempdir().unwrap();
        let value = serde_json::json!({"color": "#112233"});
        let name = files::create(dir.path(), "Mine", value.clone()).unwrap();
        let path = dir.path().join("mine.json");
        assert!(files::create(dir.path(), "mine", value.clone()).is_err());
        assert!(files::save(dir.path(), &path, "RML", value.clone()).is_err());
        files::save(dir.path(), &path, &name, value.clone()).unwrap();
        std::fs::write(&path, "{broken").unwrap();
        assert!(files::save(dir.path(), &path, "Other", value).is_err());
        assert!(files::delete(&path).is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "{broken");
    }

    #[test]
    fn nothing_is_overwritten_by_export_or_over_a_broken_file() {
        let dir = tempfile::tempdir().unwrap();
        let own = dir.path().join("gui.json");
        let other = dir.path().join("other.json");
        let blocks = [HomeBlock::Play];
        assert_eq!(moved(&blocks, 0, true), blocks);
        std::fs::write(&own, "{broken").unwrap();
        std::fs::write(&other, "{}").unwrap();
        let store = Store::at(own.clone());
        assert!(store.replace(None).is_err());
        assert!(store.replace(Some(&other)).is_err());
        assert_eq!(std::fs::read_to_string(&own).unwrap(), "{broken");
        std::fs::write(&own, "{}").unwrap();
        std::fs::write(&other, "kept").unwrap();
        assert!(store.export(&other).is_err());
        assert!(files::export(&serde_json::json!({}), &other).is_err());
        assert_eq!(std::fs::read_to_string(&other).unwrap(), "kept");
    }
}
