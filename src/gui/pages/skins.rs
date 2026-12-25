//! Skins of Ely.by: the catalogue, the own ones, and what is worn.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use iced::widget::{Id, column, container, row, space};
use iced::{Center, Fill, Task};
use rmlib::extra::ely::skins::{
    ElySkins, MAX_SKIN_SIZE, SkinEdit, SkinFilter, SkinFormat, SkinInfo, SkinKind, SkinSort,
    SkinType, png_dimensions, resolve_session, save_png,
};

use super::{Env, Header, Page, blocking};
use crate::gui::effect::{Do, Effect};
use crate::gui::icons::Icon;
use crate::gui::images::block;
use crate::gui::route::{Route, Section};
use crate::gui::strings::{self, skins as words};
use crate::gui::tasks::{Changed, Job};
use crate::gui::widgets::button::{surface, text_button};
use crate::gui::widgets::data::badge;
use crate::gui::widgets::dialog::{Confirm, Dialog};
use crate::gui::widgets::feedback::{self, Kind};
use crate::gui::widgets::forms::{card, check};
use crate::gui::widgets::input::{Segment, field, labelled, segments, select, tabs};
use crate::gui::widgets::tiles::tiles;
use crate::gui::widgets::{Element, icon};
use crate::shared::accounts::{SkinRow, SkinSource, skins};
use crate::shared::images::Source;
use crate::shared::text::sanitize;
use crate::shared::{Outcome, error};

/// The session of the site, from the directory `dir` or the configured one.
fn site(dir: Option<&Path>) -> Outcome<ElySkins> {
    resolve_session(None, dir)
        .map(ElySkins::new)
        .map_err(|_| words::NEEDS_LOGIN.to_string())
}

/// What the site says about one skin.
#[derive(Clone, Debug, Default)]
pub struct Detail {
    pub name: String,
    pub description: String,
    pub uploader: String,
    pub kind: Option<SkinKind>,
    pub slim: bool,
    pub tags: Vec<String>,
}

impl From<SkinInfo> for Detail {
    fn from(skin: SkinInfo) -> Self {
        Self {
            name: sanitize(skin.name.as_deref().unwrap_or_default()),
            description: sanitize(skin.description.as_deref().unwrap_or_default()),
            uploader: sanitize(&skin.uploader.map(|u| u.nickname).unwrap_or_default()),
            kind: skin.kind.and_then(SkinKind::from_id),
            slim: skin.is_slim,
            tags: skin.tags.iter().map(|t| sanitize(t)).collect(),
        }
    }
}

/// Who is signed in and what they wear.
#[derive(Clone, Debug, Default)]
pub struct Me {
    pub nickname: String,
    pub worn: Option<u64>,
}

/// A value of a filter that may be any.
#[derive(Clone, Debug, PartialEq)]
pub struct Choice<T>(pub Option<T>, pub &'static str);

impl<T> std::fmt::Display for Choice<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.1)
    }
}

fn kinds() -> Vec<Choice<SkinKind>> {
    let any = std::iter::once(Choice(None, words::ANY_KIND));
    let all = (0..10).filter_map(SkinKind::from_id);
    any.chain(all.map(|k| Choice(Some(k), k.name()))).collect()
}

fn models() -> Vec<Choice<SkinType>> {
    vec![
        Choice(None, words::ANY_MODEL),
        Choice(Some(SkinType::New), words::CLASSIC),
        Choice(Some(SkinType::Slim), words::SLIM),
        Choice(Some(SkinType::Old), words::OLD),
    ]
}

fn colors() -> Vec<Choice<&'static str>> {
    let any = std::iter::once(Choice(None, words::ANY_COLOR));
    any.chain(words::COLORS.map(|(name, hex)| Choice(Some(hex), name)))
        .collect()
}

#[derive(Clone, Debug, Default)]
struct Filter {
    tag: String,
    uploader: String,
    kind: Option<SkinKind>,
    model: Option<SkinType>,
    color: Option<&'static str>,
    newest: bool,
    sensitive: bool,
}

impl Filter {
    fn of(&self, page: u32) -> SkinFilter {
        let some = |text: &str| Some(text.trim().to_string()).filter(|t| !t.is_empty());
        SkinFilter {
            page,
            sort: Some(if self.newest {
                SkinSort::Time
            } else {
                SkinSort::Best
            }),
            skin_type: self.model,
            kind: self.kind,
            tags: some(&self.tag).into_iter().collect(),
            color: self.color.map(str::to_string),
            uploader: some(&self.uploader),
            sensitive: self.sensitive,
        }
    }
}

enum Window {
    Upload {
        path: String,
        /// Width, height and length of the file that was looked at.
        checked: Option<Outcome<(u32, u32, usize)>>,
    },
    Download {
        id: u64,
        path: String,
        convert: bool,
    },
    Edit {
        id: u64,
        was: Detail,
        now: Detail,
        tags: String,
    },
}

#[derive(Default)]
pub struct Skins {
    source: SkinSource,
    filter: Filter,
    rows: Vec<Arc<SkinRow>>,
    page: u32,
    pages: u32,
    loaded: bool,
    error: Option<String>,
    asked: u64,
    chosen: Option<Arc<SkinRow>>,
    detail: Option<Outcome<Detail>>,
    /// Shown without the outer layer.
    inner: bool,
    /// `None` without a login of the site.
    me: Option<Me>,
    signed: bool,
    window: Option<Window>,
    /// Tags and uploaders the site suggests for what is typed.
    suggested: Vec<String>,
    suggesting: u64,
    for_uploader: bool,
}

#[derive(Clone, Debug)]
pub enum Message {
    Loaded(u64, Outcome<(Vec<SkinRow>, u32)>),
    Session(bool),
    Me(Option<Me>),
    Source(SkinSource),
    Tag(String),
    Uploader(String),
    Suggested(u64, Vec<String>),
    Suggestion(String),
    Kind(Option<SkinKind>),
    Model(Option<SkinType>),
    Color(Option<&'static str>),
    Newest(bool),
    Sensitive(bool),
    Search,
    Clear,
    Page(u32),
    Choose(Arc<SkinRow>),
    Detail(u64, Outcome<Detail>),
    Outer(bool),
    Go(Route),
    AskWear(u64),
    Wear(u64),
    AskTakeOff,
    TakeOff,
    AskDelete(u64),
    Delete(u64),
    Upload,
    Download(u64),
    Edit(u64),
    Path(String),
    Convert(bool),
    Name(String),
    Description(String),
    Tags(String),
    EditKind(Option<SkinKind>),
    Slim(bool),
    Check,
    Checked(Outcome<(u32, u32, usize)>),
    Submit,
    Saved(Outcome<String>),
    Overwrite(u64, PathBuf, bool),
    Close,
}

/// Reads a skin that is to be uploaded.
fn read_png(path: &Path) -> Outcome<(Vec<u8>, u32, u32)> {
    let data = std::fs::metadata(path).map_err(error)?;
    if !data.is_file() || data.len() > MAX_SKIN_SIZE as u64 {
        return Err(words::FILE_HELP.into());
    }
    let png = std::fs::read(path).map_err(error)?;
    let (width, height) = png_dimensions(&png).map_err(error)?;
    Ok((png, width, height))
}

/// Writes the texture; an existing file stays unless `overwrite`.
fn write(path: &Path, png: &[u8], overwrite: bool) -> Outcome<String> {
    save_png(path, png, overwrite).map_err(error)?;
    Ok(words::saved(&sanitize(&path.display().to_string())))
}

fn download(id: u64, path: PathBuf, convert: bool, overwrite: bool) -> Effect<Message> {
    Do::Run(Task::future(async move {
        let format = if convert {
            SkinFormat::Convert
        } else {
            SkinFormat::Original
        };
        let done = match ElySkins::anonymous().download(id, format).await {
            Ok(png) => tokio::task::spawn_blocking(move || write(&path, &png, overwrite))
                .await
                .unwrap_or_else(|_| Err(strings::INTERNAL_ERROR.into())),
            Err(e) => Err(error(e)),
        };
        Message::Saved(done)
    }))
    .into()
}

/// A change of what is worn.
fn wear(dir: Option<PathBuf>, id: Option<u64>) -> Effect<Message> {
    let job = Job::online(
        words::changing(),
        Changed::Library,
        move |progress| async move {
            progress.whole(true);
            let site = site(dir.as_deref())?;
            let done = match id {
                Some(id) => site.apply(id).await,
                None => site.takeoff().await,
            };
            let done = done.map_err(error)?;
            Ok(words::changed(done.previous, done.current))
        },
    );
    Do::Start(job).into()
}

impl Skins {
    /// Asks the site for the page of the list.
    fn load(&mut self, env: &Env) -> Effect<Message> {
        self.asked += 1;
        self.page = self.page.max(1);
        (self.loaded, self.error) = (false, None);
        // No network in tests
        if env.sandbox().is_some() {
            return Effect::none();
        }
        let (asked, source, filter) = (self.asked, self.source, self.filter.of(self.page));
        let found = skins(source, filter);
        Do::Run(Task::future(found).map(move |r| Message::Loaded(asked, r))).into()
    }

    fn who(&self, env: &Env) -> Effect<Message> {
        if env.sandbox().is_some() {
            return Effect::none();
        }
        Do::Run(Task::future(async {
            let Ok(site) = site(None) else {
                return Message::Session(false);
            };
            let me = site.whoami().await.ok().map(|account| Me {
                nickname: sanitize(&account.nickname),
                worn: account.skin_id(),
            });
            Message::Me(me)
        }))
        .into()
    }

    fn search(&mut self, env: &Env) -> Effect<Message> {
        self.page = 1;
        self.suggested.clear();
        self.load(env)
    }

    fn suggest(&mut self, env: &Env, term: String, uploader: bool) -> Effect<Message> {
        self.suggesting += 1;
        self.for_uploader = uploader;
        self.suggested.clear();
        if term.trim().chars().count() < 2 || env.sandbox().is_some() {
            return Effect::none();
        }
        let asked = self.suggesting;
        Do::Run(Task::future(async move {
            let site = ElySkins::anonymous();
            let found = if uploader {
                let users = site.users(term.trim()).await.unwrap_or_default();
                users.into_iter().map(|u| u.nickname).collect()
            } else {
                site.tags(term.trim()).await.unwrap_or_default()
            };
            let found = found.iter().take(8).map(|t| sanitize(t)).collect();
            Message::Suggested(asked, found)
        }))
        .into()
    }

    fn submit(&mut self, env: &Env) -> Effect<Message> {
        let dir = env.auth();
        match self.window.take() {
            Some(Window::Upload { path, checked }) => {
                if !matches!(checked, Some(Ok(_))) {
                    self.window = Some(Window::Upload { path, checked });
                    return Effect::none();
                }
                let path = musutils::fs::expand(path.trim());
                let job = Job::online(
                    words::UPLOADING,
                    Changed::Library,
                    move |progress| async move {
                        let (png, ..) = read_png(&path)?;
                        let site = site(dir.as_deref())?;
                        progress.whole(true);
                        let done = site.upload(png).await.map_err(error)?;
                        Ok(if done.mine {
                            words::uploaded(done.id)
                        } else {
                            words::NOT_YOURS.into()
                        })
                    },
                );
                Do::Start(job).into()
            }
            Some(Window::Download { id, path, convert }) => {
                let path = musutils::fs::expand(path.trim());
                if path.exists() {
                    return Do::Confirm(Confirm {
                        title: words::OVERWRITE_TITLE.into(),
                        text: words::exists(&sanitize(&path.display().to_string())),
                        button: words::REPLACE,
                        danger: true,
                        word: None,
                        yes: Message::Overwrite(id, path, convert),
                    })
                    .into();
                }
                download(id, path, convert, false)
            }
            Some(Window::Edit { id, was, now, tags }) => {
                let tags: Vec<String> = tags
                    .split(',')
                    .map(str::trim)
                    .filter(|t| !t.is_empty())
                    .map(str::to_string)
                    .collect();
                // Only what was changed: the rest keeps its value on the site
                let change = SkinEdit {
                    name: (now.name != was.name).then_some(now.name),
                    description: (now.description != was.description).then_some(now.description),
                    kind: now.kind.filter(|k| was.kind != Some(*k)),
                    color: None,
                    tags: (tags != was.tags).then_some(tags),
                    slim: (now.slim != was.slim).then_some(now.slim),
                };
                let job = Job::online(
                    words::EDIT_TITLE,
                    Changed::Library,
                    move |progress| async move {
                        let site = site(dir.as_deref())?;
                        progress.whole(true);
                        site.edit(id, &change).await.map_err(error)?;
                        Ok(words::EDITED.into())
                    },
                );
                Do::Start(job).into()
            }
            None => Effect::none(),
        }
    }

    fn picture(&self, row: &SkinRow) -> Option<Source> {
        row.icon.as_ref().map(|s| s.with_outer(!self.inner))
    }
}

impl Page for Skins {
    type Message = Message;

    fn open(&mut self, _: &Route, env: &Env) -> Effect<Message> {
        self.window = None;
        let effect = self.who(env);
        effect.and_all(self.load(env))
    }

    fn changed(&mut self, what: Changed, env: &Env) -> Effect<Message> {
        match what {
            Changed::Library => {
                let effect = self.who(env);
                effect.and_all(self.load(env))
            }
            Changed::Servers => Effect::none(),
        }
    }

    fn update(&mut self, message: Message, env: &Env) -> Effect<Message> {
        match message {
            Message::Loaded(asked, _) if asked != self.asked => {}
            Message::Loaded(_, Ok((rows, pages))) => {
                self.rows = rows.into_iter().map(Arc::new).collect();
                (self.pages, self.loaded) = (pages, true);
                let chosen = self.chosen.as_ref().map(|c| c.id);
                if !self.rows.iter().any(|r| Some(r.id) == chosen) {
                    (self.chosen, self.detail) = (None, None);
                }
                let icons = self.rows.iter().filter_map(|r| self.picture(r));
                return Effect(icons.map(Do::Image).collect());
            }
            Message::Loaded(_, Err(e)) => (self.loaded, self.error) = (true, Some(e)),
            Message::Session(signed) => (self.signed, self.me) = (signed, None),
            Message::Me(me) => (self.signed, self.me) = (true, me),
            Message::Source(source) => {
                (self.source, self.chosen, self.detail) = (source, None, None);
                self.rows.clear();
                return self.search(env);
            }
            Message::Tag(tag) => {
                self.filter.tag = tag.clone();
                return self.suggest(env, tag, false);
            }
            Message::Uploader(name) => {
                self.filter.uploader = name.clone();
                return self.suggest(env, name, true);
            }
            Message::Suggested(asked, found) if asked == self.suggesting => {
                self.suggested = found;
            }
            Message::Suggested(..) => {}
            Message::Suggestion(word) => {
                if self.for_uploader {
                    self.filter.uploader = word;
                } else {
                    self.filter.tag = word;
                }
                return self.search(env);
            }
            Message::Kind(kind) => {
                self.filter.kind = kind;
                return self.search(env);
            }
            Message::Model(model) => {
                self.filter.model = model;
                return self.search(env);
            }
            Message::Color(color) => {
                self.filter.color = color;
                return self.search(env);
            }
            Message::Newest(newest) => {
                self.filter.newest = newest;
                return self.search(env);
            }
            Message::Sensitive(sensitive) => {
                self.filter.sensitive = sensitive;
                return self.search(env);
            }
            Message::Search => return self.search(env),
            Message::Clear => {
                self.filter = Filter::default();
                return self.search(env);
            }
            Message::Page(page) => {
                self.page = page;
                return self.load(env);
            }
            Message::Choose(row) => {
                let (id, picture) = (row.id, self.picture(&row));
                (self.chosen, self.detail) = (Some(row), None);
                let effect = Effect(picture.map(Do::Image).into_iter().collect());
                if env.sandbox().is_some() {
                    return effect;
                }
                return effect.and(Do::Run(Task::future(async move {
                    let info = ElySkins::anonymous().info(id).await;
                    Message::Detail(id, info.map(Detail::from).map_err(error))
                })));
            }
            Message::Detail(id, detail) => {
                if self.chosen.as_ref().is_some_and(|c| c.id == id) {
                    self.detail = Some(detail);
                }
            }
            Message::Outer(outer) => {
                self.inner = !outer;
                let icons = self.rows.iter().chain(&self.chosen);
                let icons = icons.filter_map(|r| self.picture(r));
                return Effect(icons.map(Do::Image).collect());
            }
            Message::Go(route) => return Do::Go(route).into(),
            Message::AskWear(id) => {
                return Do::Confirm(Confirm {
                    title: words::wear_title(id),
                    text: words::WEAR_TEXT.into(),
                    button: words::WEAR,
                    danger: false,
                    word: None,
                    yes: Message::Wear(id),
                })
                .into();
            }
            Message::Wear(id) => return wear(env.auth(), Some(id)),
            Message::AskTakeOff => {
                return Do::Confirm(Confirm {
                    title: words::TAKE_OFF_TITLE.into(),
                    text: words::TAKE_OFF_TEXT.into(),
                    button: words::TAKE_OFF,
                    danger: false,
                    word: None,
                    yes: Message::TakeOff,
                })
                .into();
            }
            Message::TakeOff => return wear(env.auth(), None),
            Message::AskDelete(id) => {
                return Do::Confirm(Confirm {
                    title: words::delete_title(id),
                    text: words::DELETE_TEXT.into(),
                    button: words::DELETE_BUTTON,
                    danger: true,
                    word: Some(id.to_string()),
                    yes: Message::Delete(id),
                })
                .into();
            }
            Message::Delete(id) => {
                let dir = env.auth();
                let title = words::deleted(id);
                let job = Job::online(title, Changed::Library, move |progress| async move {
                    let site = site(dir.as_deref())?;
                    progress.whole(true);
                    site.delete(id).await.map_err(error)?;
                    Ok(words::deleted(id))
                });
                return Do::Start(job).into();
            }
            Message::Upload => {
                self.window = Some(Window::Upload {
                    path: String::new(),
                    checked: None,
                });
                return Do::Run(iced::widget::operation::focus(Id::new(PATH))).into();
            }
            Message::Download(id) => {
                self.window = Some(Window::Download {
                    id,
                    path: format!("~/s{id}.png"),
                    convert: false,
                });
            }
            Message::Edit(id) => {
                let Some(Ok(detail)) = &self.detail else {
                    return Effect::none();
                };
                self.window = Some(Window::Edit {
                    id,
                    was: detail.clone(),
                    now: detail.clone(),
                    tags: detail.tags.join(", "),
                });
            }
            Message::Path(text) => match &mut self.window {
                Some(Window::Upload { path, checked }) => (*path, *checked) = (text, None),
                Some(Window::Download { path, .. }) => *path = text,
                _ => {}
            },
            Message::Convert(on) => {
                if let Some(Window::Download { convert, .. }) = &mut self.window {
                    *convert = on;
                }
            }
            Message::Name(text) => {
                if let Some(Window::Edit { now, .. }) = &mut self.window {
                    now.name = text;
                }
            }
            Message::Description(text) => {
                if let Some(Window::Edit { now, .. }) = &mut self.window {
                    now.description = text;
                }
            }
            Message::Tags(text) => {
                if let Some(Window::Edit { tags, .. }) = &mut self.window {
                    *tags = text;
                }
            }
            Message::EditKind(kind) => {
                if let Some(Window::Edit { now, .. }) = &mut self.window {
                    now.kind = kind;
                }
            }
            Message::Slim(slim) => {
                if let Some(Window::Edit { now, .. }) = &mut self.window {
                    now.slim = slim;
                }
            }
            Message::Check => {
                if let Some(Window::Upload { path, .. }) = &self.window {
                    let path = musutils::fs::expand(path.trim());
                    return blocking(
                        move || read_png(&path).map(|(png, w, h)| (w, h, png.len())),
                        Message::Checked,
                    );
                }
            }
            Message::Checked(result) => {
                if let Some(Window::Upload { checked, .. }) = &mut self.window {
                    *checked = Some(result);
                }
            }
            Message::Submit => return self.submit(env),
            Message::Overwrite(id, path, convert) => return download(id, path, convert, true),
            Message::Saved(Ok(text)) => return Effect::toast(Kind::Success, text),
            Message::Saved(Err(e)) => return Effect::toast(Kind::Error, e),
            Message::Close => self.window = None,
        }
        Effect::none()
    }

    fn header<'a>(&'a self, env: &'a Env) -> Header<'a, Message> {
        let ui = &env.ui;
        let upload = text_button(ui, words::UPLOAD)
            .icon(Icon::Upload)
            .primary()
            .on_press_maybe(self.signed.then_some(Message::Upload));
        let names = [
            (SkinSource::Catalogue, words::CATALOGUE, None),
            (SkinSource::Mine, words::MINE, None),
            (SkinSource::Stored, words::WARDROBE, None),
            (SkinSource::Worn, words::WORN, None),
        ];
        Header {
            subtitle: words::SUBTITLE.into(),
            actions: vec![upload.into()],
            tabs: Some(tabs(ui, names, self.source, Message::Source)),
            toolbar: (self.source != SkinSource::Worn).then(|| self.toolbar(env)),
            ..Header::new(Section::Skins.title())
        }
    }

    fn view<'a>(&'a self, env: &'a Env) -> Element<'a, Message> {
        let ui = &env.ui;
        let banner = (!self.signed).then(|| {
            let go = text_button(ui, words::ACCOUNTS)
                .small()
                .on_press(Message::Go(Route::Section(Section::Accounts)));
            feedback::banner(
                ui,
                Kind::Info,
                words::SIGNED_OUT,
                words::SIGNED_OUT_TEXT,
                Some(go.into()),
            )
        });
        let body: Element<'a, Message> = if let Some(error) = &self.error {
            let again = text_button(ui, strings::TRY_AGAIN)
                .icon(Icon::Refresh)
                .on_press(Message::Search);
            feedback::failed(ui, words::FAILED, error, vec![again.into()])
        } else if !self.loaded {
            feedback::loading_tiles(ui, 3, 6)
        } else {
            let width = ui.page_width();
            let side = if width > 700.0 { 280.0 } else { 0.0 };
            let columns = (((width - side - 24.0) / 150.0) as usize).max(2);
            let grid = self.grid(env, columns);
            let detail = self.side(env);
            if side > 0.0 {
                row![container(grid).width(Fill), container(detail).width(side)]
                    .spacing(24)
                    .into()
            } else {
                column![detail, grid].spacing(16).into()
            }
        };
        column![banner, body].spacing(16).into()
    }

    fn dialog<'a>(&'a self, env: &'a Env) -> Option<Dialog<'a, Message>> {
        let ui = &env.ui;
        let cancel = text_button(ui, strings::CANCEL).on_press(Message::Close);
        let submit = |word: &'static str, ready: bool| {
            text_button(ui, word)
                .primary()
                .on_press_maybe(ready.then_some(Message::Submit))
        };
        let (title, body, button): (&str, Element<'a, Message>, Element<'a, Message>) =
            match self.window.as_ref()? {
                Window::Upload { path, checked } => {
                    let input = field(ui, PATH, "~/skin.png", path, false, Message::Path)
                        .on_submit(Message::Check);
                    let found = checked.as_ref().map(|result| match result {
                        Ok((w, h, len)) => ui.text(words::checked(*w, *h, *len)),
                        Err(e) => ui.text(e.as_str()).color(ui.c.error.text),
                    });
                    let body = column![
                        labelled(ui, words::FILE, input, Some(words::FILE_HELP), None),
                        found
                    ]
                    .spacing(10);
                    let button: Element<'a, Message> = if matches!(checked, Some(Ok(_))) {
                        submit(words::UPLOAD_BUTTON, true).into()
                    } else {
                        text_button(ui, words::CHECK)
                            .primary()
                            .on_press(Message::Check)
                            .into()
                    };
                    (words::UPLOAD, body.into(), button)
                }
                Window::Download { path, convert, .. } => {
                    let input =
                        field(ui, PATH, "", path, false, Message::Path).on_submit(Message::Submit);
                    let body = column![
                        labelled(ui, words::SAVE_AS, input, None, None),
                        check(ui, words::CONVERT, *convert, Message::Convert)
                    ]
                    .spacing(10);
                    let ready = !path.trim().is_empty();
                    (
                        words::DOWNLOAD,
                        body.into(),
                        submit(words::SAVE, ready).into(),
                    )
                }
                Window::Edit { now, tags, .. } => {
                    let name = field(ui, PATH, "", &now.name, false, Message::Name);
                    let about = field(
                        ui,
                        "skin-description",
                        "",
                        &now.description,
                        false,
                        Message::Description,
                    );
                    let tags = field(ui, "skin-tags", "", tags, false, Message::Tags);
                    let chosen = kinds().into_iter().find(|k| k.0 == now.kind);
                    let kind = select(ui, kinds(), chosen, |c| Message::EditKind(c.0));
                    let models = [
                        (false, Segment::Word(words::CLASSIC)),
                        (true, Segment::Word(words::SLIM)),
                    ];
                    let body = column![
                        labelled(ui, words::NAME, name, None, None),
                        labelled(ui, words::DESCRIPTION, about, None, None),
                        labelled(ui, words::TAGS, tags, Some(words::TAGS_HELP), None),
                        labelled(ui, words::KIND, kind, None, None),
                        labelled(
                            ui,
                            words::MODEL,
                            segments(ui, models, now.slim, Message::Slim),
                            None,
                            None
                        )
                    ]
                    .spacing(10);
                    let ready = !now.name.trim().is_empty();
                    (
                        words::EDIT_TITLE,
                        body.into(),
                        submit(words::SAVE, ready).into(),
                    )
                }
            };
        Some(Dialog {
            title: title.into(),
            body,
            buttons: vec![cancel.into(), button],
            close: Message::Close,
            drawer: false,
        })
    }
}

/// The first field of a dialog.
const PATH: &str = "skin-path";

impl Skins {
    fn toolbar<'a>(&'a self, env: &'a Env) -> Element<'a, Message> {
        let ui = &env.ui;
        let filter = &self.filter;
        let tag = field(ui, "skin-tag", words::TAG, &filter.tag, false, Message::Tag)
            .on_submit(Message::Search)
            .width(150);
        let uploader = field(
            ui,
            "skin-uploader",
            words::UPLOADER,
            &filter.uploader,
            false,
            Message::Uploader,
        )
        .on_submit(Message::Search)
        .width(150);
        let kind = kinds().into_iter().find(|k| k.0 == filter.kind);
        let kind = select(ui, kinds(), kind, |c| Message::Kind(c.0));
        let model = models().into_iter().find(|m| m.0 == filter.model);
        let model = select(ui, models(), model, |c| Message::Model(c.0));
        let color = colors().into_iter().find(|c| c.0 == filter.color);
        let color = select(ui, colors(), color, |c| Message::Color(c.0));
        let sorts = [
            (false, Segment::Word(words::BEST)),
            (true, Segment::Word(words::NEWEST)),
        ];
        let sort = segments(ui, sorts, filter.newest, Message::Newest);
        let sensitive = check(ui, words::SENSITIVE, filter.sensitive, Message::Sensitive);
        let set = !filter.tag.is_empty()
            || !filter.uploader.is_empty()
            || filter.kind.is_some()
            || filter.model.is_some()
            || filter.color.is_some()
            || filter.newest
            || filter.sensitive;
        let clear = set.then(|| {
            text_button(ui, words::CLEAR)
                .ghost()
                .small()
                .on_press(Message::Clear)
        });
        let line = row![tag, kind, model, color, uploader, sort, sensitive, clear]
            .spacing(10)
            .align_y(Center)
            .wrap();
        let suggested = (!self.suggested.is_empty()).then(|| {
            let chips = self.suggested.iter().map(|word| {
                text_button(ui, word.as_str())
                    .small()
                    .on_press(Message::Suggestion(word.clone()))
                    .into()
            });
            row(chips).spacing(6).wrap()
        });
        column![line, suggested].spacing(8).into()
    }

    fn figure<'a>(&self, env: &'a Env, row: &SkinRow, height: f32) -> Element<'a, Message> {
        let ui = &env.ui;
        let picture = self.picture(row);
        let content: Element<'a, Message> = match picture.and_then(|s| env.images.get(&s)) {
            Some(picture) => iced::widget::image(picture.handle.clone())
                .height(height)
                .filter_method(iced::widget::image::FilterMethod::Nearest)
                .into(),
            None => icon(Icon::Shirt, 40.0, ui.c.text_quiet).into(),
        };
        container(content).center_x(Fill).center_y(height).into()
    }

    fn grid<'a>(&'a self, env: &'a Env, columns: usize) -> Element<'a, Message> {
        let ui = &env.ui;
        if self.rows.is_empty() {
            return feedback::empty(ui, block("chest"), words::NONE, words::NONE_TEXT, vec![]);
        }
        let worn = self.me.as_ref().and_then(|m| m.worn);
        let chosen = self.chosen.as_ref().map(|c| c.id);
        let cards = self.rows.iter().map(|row_| {
            let mark =
                (worn == Some(row_.id)).then(|| badge(ui, Some(ui.c.success), None, words::WORN));
            let line =
                row![ui.small(format!("#{}", row_.id)), space().width(Fill), mark].align_y(Center);
            let content = column![self.figure(env, row_, 150.0), line].spacing(8);
            let ground = if chosen == Some(row_.id) {
                ui.c.hover
            } else {
                ui.c.raised
            };
            surface(
                ui,
                container(content).padding(10),
                Some(ground),
                ui.size.radius_large(),
                Some(Message::Choose(Arc::clone(row_))),
            )
            .into()
        });
        let turn = |word, page: u32, on: bool| {
            text_button(ui, word)
                .small()
                .on_press_maybe(on.then_some(Message::Page(page)))
        };
        let pager = (self.pages > 1).then(|| {
            row![
                turn(words::PREVIOUS, self.page.saturating_sub(1), self.page > 1),
                ui.small(words::page(self.page, self.pages)),
                turn(words::NEXT, self.page + 1, self.page < self.pages)
            ]
            .spacing(12)
            .align_y(Center)
        });
        column![
            tiles(ui, columns, cards),
            pager,
            ui.small(words::NO_NAME_SEARCH).color(ui.c.text_quiet)
        ]
        .spacing(12)
        .into()
    }

    fn side<'a>(&'a self, env: &'a Env) -> Element<'a, Message> {
        let ui = &env.ui;
        let Some(skin) = &self.chosen else {
            return card(ui, ui.muted(words::CHOOSE));
        };
        let id = skin.id;
        let detail = self.detail.as_ref().and_then(|d| d.as_ref().ok());
        let problem = self.detail.as_ref().and_then(|d| d.as_ref().err());
        let title = detail
            .map(|d| d.name.as_str())
            .filter(|n| !n.is_empty())
            .map_or_else(|| format!("#{id}"), str::to_string);
        let model = if skin.slim {
            words::SLIM
        } else {
            words::CLASSIC
        };
        let (wearers, views) = (skin.wearers.to_string(), skin.views.to_string());
        let tags = skin.tags.join(", ");
        let mut facts = vec![
            (words::MODEL, model.to_string()),
            (words::WORN_BY, wearers),
            (words::VIEWS, views),
            (words::TAGS, tags),
        ];
        if let Some(detail) = detail {
            facts.push((words::BY, detail.uploader.clone()));
            if let Some(kind) = detail.kind {
                facts.push((words::KIND, kind.name().into()));
            }
            if !detail.description.is_empty() {
                facts.push((words::DESCRIPTION, detail.description.clone()));
            }
        }
        let facts = column(facts.into_iter().map(|(name, value)| {
            row![
                container(ui.small(name).color(ui.c.text_quiet)).width(96),
                ui.small(value).width(Fill)
            ]
            .spacing(8)
            .into()
        }))
        .spacing(6);
        let worn = self.me.as_ref().and_then(|m| m.worn) == Some(id);
        let own = self.source == SkinSource::Mine
            || self
                .me
                .as_ref()
                .zip(detail)
                .is_some_and(|(me, d)| me.nickname == d.uploader);
        let wear: Element<'a, Message> = if worn {
            text_button(ui, words::TAKE_OFF)
                .on_press(Message::AskTakeOff)
                .into()
        } else {
            text_button(ui, words::WEAR)
                .icon(Icon::Shirt)
                .primary()
                .on_press_maybe(self.signed.then_some(Message::AskWear(id)))
                .into()
        };
        let mut actions = vec![
            wear,
            text_button(ui, words::DOWNLOAD)
                .icon(Icon::Download)
                .on_press(Message::Download(id))
                .into(),
        ];
        if own && self.signed {
            actions.push(
                text_button(ui, words::EDIT)
                    .icon(Icon::Edit)
                    .on_press_maybe(detail.map(|_| Message::Edit(id)))
                    .into(),
            );
            actions.push(
                text_button(ui, words::DELETE)
                    .icon(Icon::Trash)
                    .ghost()
                    .on_press(Message::AskDelete(id))
                    .into(),
            );
        }
        card(
            ui,
            column![
                self.figure(env, skin, 220.0),
                ui.heading(title, crate::gui::theme::LG),
                check(ui, words::OUTER, !self.inner, Message::Outer),
                facts,
                problem.map(|e| ui.small(e.as_str()).color(ui.c.error.text)),
                row(actions).spacing(8).wrap()
            ]
            .spacing(12),
        )
    }
}

#[cfg(test)]
impl Skins {
    pub fn show(&mut self, rows: Vec<SkinRow>, chosen: usize, detail: Detail) {
        self.rows = rows.into_iter().map(Arc::new).collect();
        (self.loaded, self.page, self.pages) = (true, 1, 3);
        self.chosen = self.rows.get(chosen).cloned();
        self.detail = Some(Ok(detail));
        self.signed = true;
        self.me = Some(Me {
            nickname: "miralind".into(),
            worn: self.rows.get(1).map(|r| r.id),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_download_does_not_replace_a_file_unasked() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("skin.png");
        std::fs::write(&file, b"mine").unwrap();
        assert!(write(&file, b"theirs", false).is_err());
        assert_eq!(std::fs::read(&file).unwrap(), b"mine");
        write(&file, b"theirs", true).unwrap();
        assert_eq!(std::fs::read(&file).unwrap(), b"theirs");
    }
}
