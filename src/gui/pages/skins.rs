//! Skins of Ely.by: the catalogue, the own ones, and what is worn.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use iced::widget::image::{FilterMethod, Handle};
use iced::widget::{Id, column, container, mouse_area, row};
use iced::{Center, ContentFit, Fill, Point, Task, mouse};
use rmlib::extra::ely::skins::{
    ElySkins, MAX_SKIN_SIZE, SiteAccounts, SkinEdit, SkinFilter, SkinFormat, SkinInfo, SkinKind,
    SkinSort, SkinType, png_dimensions, save_png, site_accounts_at,
};

use super::{Env, Header, Page, SiteChoice, blocking};
use crate::gui::effect::{Do, Effect};
use crate::gui::icons::Icon;
use crate::gui::images::block;
use crate::gui::route::{Route, Section};
use crate::gui::skin3d::{self, Quality, View};
use crate::gui::strings::{self, skins as words};
use crate::gui::tasks::{Changed, Job};
use crate::gui::widgets::button::{surface, text_button};
use crate::gui::widgets::data::badge;
use crate::gui::widgets::dialog::{Confirm, Dialog, scroll};
use crate::gui::widgets::feedback::{self, Kind};
use crate::gui::widgets::forms::{card, check};
use crate::gui::widgets::input::{Segment, field, labelled, segments, select, tabs};
use crate::gui::widgets::tiles::tiles;
use crate::gui::widgets::{Element, icon};
use crate::shared::accounts::{SkinRow, SkinSource, site_session, skins, worn};
use crate::shared::images::Source;
use crate::shared::text::sanitize;
use crate::shared::{Outcome, error};

/// The size the large model is drawn at; it is fitted into its place.
const MODEL: (u32, u32) = (400, 640);

/// The session of the site of `account`, from the directory `dir` or the configured one.
fn site(dir: Option<&Path>, account: Option<&str>) -> Outcome<ElySkins> {
    site_session(dir, account)
        .map(ElySkins::new)
        .map_err(|_| words::needs_login().to_string())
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
    pub worn: Option<SkinRow>,
}

impl Me {
    fn worn_id(&self) -> Option<u64> {
        self.worn.as_ref().map(|skin| skin.id)
    }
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
    let any = std::iter::once(Choice(None, words::any_kind()));
    let all = (0..10).filter_map(SkinKind::from_id);
    any.chain(all.map(|k| Choice(Some(k), k.name()))).collect()
}

fn models() -> Vec<Choice<SkinType>> {
    vec![
        Choice(None, words::any_model()),
        Choice(Some(SkinType::New), words::classic()),
        Choice(Some(SkinType::Slim), words::slim()),
        Choice(Some(SkinType::Old), words::old()),
    ]
}

fn colors() -> Vec<Choice<&'static str>> {
    let any = std::iter::once(Choice(None, words::any_color()));
    any.chain(words::colors().map(|(name, hex)| Choice(Some(hex), name)))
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
    sites: SiteAccounts,
    /// The site account that is used; `None` for the current one.
    account: Option<String>,
    /// Answers about an account that is no longer chosen are dropped.
    asked_me: u64,
    /// Of the large model.
    view: Option<View>,
    pointer: Option<Point>,
    held: bool,
    /// The large model as it was last drawn, and of what.
    drawn: RefCell<Option<(Drawn, Handle)>>,
    /// It is drawn in the background now.
    drawing: bool,
}

/// What a picture of the large model shows.
#[derive(Clone, Debug, PartialEq)]
pub struct Drawn {
    texture: Source,
    slim: bool,
    outer: bool,
    view: View,
    quality: Quality,
}

impl Drawn {
    fn same_skin(&self, other: &Self) -> bool {
        (&self.texture, self.slim, self.outer) == (&other.texture, other.slim, other.outer)
    }

    fn draw(&self, skin: &image::RgbaImage) -> Option<Handle> {
        let ((width, height), view) = (MODEL, self.view);
        let (slim, outer, quality) = (self.slim, self.outer, self.quality);
        let picture = skin3d::render(skin, slim, outer, view, width, height, quality)?;
        Some(Handle::from_rgba(width, height, picture.into_raw()))
    }
}

#[derive(Clone, Debug)]
pub enum Message {
    Loaded(u64, Outcome<(Vec<SkinRow>, u32)>),
    Session(u64, bool),
    Me(u64, Option<Me>),
    Sites(Outcome<SiteAccounts>),
    Account(Option<String>),
    Grab,
    Release,
    Drag(Point),
    /// The model was drawn in the background.
    Turned(Box<Drawn>, Option<Handle>),
    Undrawn,
    Zoom(f32),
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
        return Err(words::file_help().into());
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
                .unwrap_or_else(|_| Err(strings::internal_error().into())),
            Err(e) => Err(error(e)),
        };
        Message::Saved(done)
    }))
    .into()
}

/// A change of what is worn.
fn wear(dir: Option<PathBuf>, account: Option<String>, id: Option<u64>) -> Effect<Message> {
    let job = Job::online(
        words::changing(),
        Changed::Library,
        move |progress| async move {
            progress.whole(true);
            let site = site(dir.as_deref(), account.as_deref())?;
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
        let found = skins(source, filter, self.account.clone());
        Do::Run(Task::future(found).map(move |r| Message::Loaded(asked, r))).into()
    }

    fn who(&mut self, env: &Env) -> Effect<Message> {
        self.asked_me += 1;
        if env.sandbox().is_some() {
            return Effect::none();
        }
        let (asked, account) = (self.asked_me, self.account.clone());
        Do::Run(Task::future(async move {
            let Ok(site) = site(None, account.as_deref()) else {
                return Message::Session(asked, false);
            };
            let me = match site.whoami().await {
                Ok(account) => Some(Me {
                    nickname: sanitize(&account.nickname),
                    worn: worn(&site, account).await,
                }),
                Err(_) => None,
            };
            Message::Me(asked, me)
        }))
        .into()
    }

    fn accounts(env: &Env) -> Effect<Message> {
        let dir = env.auth();
        // Only the sandbox of the tests may be read there
        blocking(
            move || site_accounts_at(dir.as_deref()).map_err(error),
            Message::Sites,
        )
    }

    fn worn_skin(&self) -> Option<&SkinRow> {
        self.me.as_ref()?.worn.as_ref()
    }

    /// The skin on the large model: the chosen one, or else the one worn.
    fn shown(&self) -> Option<&SkinRow> {
        self.chosen.as_deref().or_else(|| self.worn_skin())
    }

    /// The texture of a skin, and whether its arms are slim.
    fn texture(row: &SkinRow) -> Option<(Source, bool)> {
        match row.icon.as_ref()? {
            Source::Skin { url, slim, .. } => Some((Source::Texture(url.clone()), *slim)),
            _ => None,
        }
    }

    fn load_texture(row: &SkinRow) -> Effect<Message> {
        let texture = Self::texture(row).map(|(source, _)| Do::Image(source));
        Effect(texture.into_iter().collect())
    }

    /// The picture of the card of a skin.
    fn picture(&self, row: &SkinRow) -> Option<Source> {
        match row.icon.as_ref()? {
            Source::Skin { url, slim, .. } => Some(Source::Model {
                url: url.clone(),
                slim: *slim,
                outer: !self.inner,
            }),
            other => Some(other.clone()),
        }
    }

    fn view_of_model(&self) -> View {
        self.view.unwrap_or(View::THREE_QUARTER)
    }

    /// What the large model is to show now.
    fn wanted(&self) -> Option<Drawn> {
        let (texture, slim) = Self::texture(self.shown()?)?;
        Some(Drawn {
            texture,
            slim,
            outer: !self.inner,
            view: self.view_of_model(),
            quality: if self.held {
                Quality::Quick
            } else {
                Quality::Smooth
            },
        })
    }

    fn skin_of(what: &Drawn, env: &Env) -> Option<image::RgbaImage> {
        let Handle::Rgba {
            width,
            height,
            pixels,
            ..
        } = &env.images.get(&what.texture)?.handle
        else {
            return None;
        };
        image::RgbaImage::from_raw(*width, *height, pixels.to_vec())
    }

    /// Draws the model from another side in the background, one picture at a time:
    /// the window goes on, and what the mouse passed meanwhile is left out.
    fn turn(&mut self, env: &Env) -> Effect<Message> {
        let Some(what) = self.wanted().filter(|_| !self.drawing) else {
            return Effect::none();
        };
        let drawn = self.drawn.get_mut().as_ref();
        if drawn.is_none_or(|(was, _)| *was == what || !was.same_skin(&what)) {
            return Effect::none();
        }
        let Some(skin) = Self::skin_of(&what, env) else {
            return Effect::none();
        };
        self.drawing = true;
        Do::Run(Task::future(async move {
            let draw = move || (what.draw(&skin), what);
            match tokio::task::spawn_blocking(draw).await {
                Ok((handle, what)) => Message::Turned(Box::new(what), handle),
                Err(_) => Message::Undrawn,
            }
        }))
        .into()
    }

    /// The large model. Another skin is drawn at once, the same one from another
    /// side by [`Self::turn`].
    fn model(&self, env: &Env) -> Option<Handle> {
        let what = self.wanted()?;
        let mut drawn = self.drawn.borrow_mut();
        if let Some((was, handle)) = &*drawn
            && was.same_skin(&what)
        {
            return Some(handle.clone());
        }
        let handle = what.draw(&Self::skin_of(&what, env)?)?;
        *drawn = Some((what, handle.clone()));
        Some(handle)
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
        let (dir, account) = (env.auth(), self.account.clone());
        match self.window.take() {
            Some(Window::Upload { path, checked }) => {
                if !matches!(checked, Some(Ok(_))) {
                    self.window = Some(Window::Upload { path, checked });
                    return Effect::none();
                }
                let path = musutils::fs::expand(path.trim());
                let job = Job::online(
                    words::uploading(),
                    Changed::Library,
                    move |progress| async move {
                        let (png, ..) = read_png(&path)?;
                        let site = site(dir.as_deref(), account.as_deref())?;
                        progress.whole(true);
                        let done = site.upload(png).await.map_err(error)?;
                        Ok(if done.mine {
                            words::uploaded(done.id)
                        } else {
                            words::not_yours().into()
                        })
                    },
                );
                Do::Start(job).into()
            }
            Some(Window::Download { id, path, convert }) => {
                let path = musutils::fs::expand(path.trim());
                if path.exists() {
                    return Do::Confirm(Confirm {
                        title: words::overwrite_title().into(),
                        text: words::exists(&sanitize(&path.display().to_string())),
                        button: words::replace(),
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
                    words::edit_title(),
                    Changed::Library,
                    move |progress| async move {
                        let site = site(dir.as_deref(), account.as_deref())?;
                        progress.whole(true);
                        site.edit(id, &change).await.map_err(error)?;
                        Ok(words::edited().into())
                    },
                );
                Do::Start(job).into()
            }
            None => Effect::none(),
        }
    }
}

impl Page for Skins {
    type Message = Message;

    fn open(&mut self, route: &Route, env: &Env) -> Effect<Message> {
        self.window = None;
        let account = match route {
            Route::SkinsOf(name) => Some(name.clone()),
            _ => None,
        };
        if account != self.account {
            self.account = account;
            self.forget_account();
        }
        self.held = false;
        let effect = Self::accounts(env).and_all(self.who(env));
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
            Message::Session(asked, _) | Message::Me(asked, _) if asked != self.asked_me => {}
            Message::Session(_, signed) => (self.signed, self.me) = (signed, None),
            Message::Me(_, me) => {
                (self.signed, self.me) = (true, me);
                return self
                    .worn_skin()
                    .map_or_else(Effect::none, Self::load_texture);
            }
            Message::Sites(sites) => {
                // What cannot be read shows when it is used
                self.sites = sites.unwrap_or_default();
                let gone = |name: &String| !self.sites.names.contains(name);
                if self.account.as_ref().is_some_and(gone) {
                    self.account = None;
                    self.forget_account();
                    let effect = self.who(env);
                    return effect.and_all(self.load(env));
                }
            }
            Message::Account(account) => {
                if account != self.account {
                    self.account = account;
                    self.forget_account();
                    let effect = self.who(env);
                    return effect.and_all(self.search(env));
                }
            }
            Message::Grab => self.held = true,
            Message::Release => {
                self.held = false;
                return self.turn(env);
            }
            Message::Undrawn => self.drawing = false,
            Message::Turned(what, handle) => {
                self.drawing = false;
                if let Some(handle) = handle {
                    *self.drawn.get_mut() = Some((*what, handle));
                    // It may have been turned further meanwhile
                    return self.turn(env);
                }
            }
            Message::Drag(at) => {
                if let Some(from) = self.pointer.replace(at)
                    && self.held
                {
                    let view = self.view_of_model();
                    self.view = Some(view.dragged(at.x - from.x, at.y - from.y));
                    return self.turn(env);
                }
            }
            Message::Zoom(steps) => {
                self.view = Some(self.view_of_model().zoomed(steps));
                return self.turn(env);
            }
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
                let texture = Self::load_texture(self.chosen.as_deref().expect("just set"));
                let effect = Effect(picture.map(Do::Image).into_iter().collect()).and_all(texture);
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
                    text: words::wear_text().into(),
                    button: words::wear(),
                    danger: false,
                    word: None,
                    yes: Message::Wear(id),
                })
                .into();
            }
            Message::Wear(id) => return wear(env.auth(), self.account.clone(), Some(id)),
            Message::AskTakeOff => {
                return Do::Confirm(Confirm {
                    title: words::take_off_title().into(),
                    text: words::take_off_text().into(),
                    button: words::take_off(),
                    danger: false,
                    word: None,
                    yes: Message::TakeOff,
                })
                .into();
            }
            Message::TakeOff => return wear(env.auth(), self.account.clone(), None),
            Message::AskDelete(id) => {
                return Do::Confirm(Confirm {
                    title: words::delete_title(id),
                    text: words::delete_text().into(),
                    button: words::delete_button(),
                    danger: true,
                    word: Some(id.to_string()),
                    yes: Message::Delete(id),
                })
                .into();
            }
            Message::Delete(id) => {
                let (dir, account) = (env.auth(), self.account.clone());
                let title = words::deleted(id);
                let job = Job::online(title, Changed::Library, move |progress| async move {
                    let site = site(dir.as_deref(), account.as_deref())?;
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
        let upload = text_button(ui, words::upload())
            .icon(Icon::Upload)
            .primary()
            .on_press_maybe(self.signed.then_some(Message::Upload));
        let names = [
            (SkinSource::Catalogue, words::catalogue(), None),
            (SkinSource::Mine, words::mine(), None),
            (SkinSource::Stored, words::wardrobe(), None),
            (SkinSource::Worn, words::worn(), None),
        ];
        Header {
            subtitle: words::subtitle().into(),
            actions: self
                .chooser(env)
                .into_iter()
                .chain([upload.into()])
                .collect(),
            tabs: Some(tabs(ui, names, self.source, Message::Source)),
            // The list scrolls on its own, beside the model
            fill: true,
            ..Header::new(Section::Skins.title())
        }
    }

    fn view<'a>(&'a self, env: &'a Env) -> Element<'a, Message> {
        let ui = &env.ui;
        let banner = (!self.signed).then(|| {
            let go = text_button(ui, words::accounts())
                .small()
                .on_press(Message::Go(Route::Section(Section::Accounts)));
            feedback::banner(
                ui,
                Kind::Info,
                words::signed_out(),
                words::signed_out_text(),
                Some(go.into()),
            )
        });
        let body: Element<'a, Message> = if let Some(error) = &self.error {
            let again = text_button(ui, strings::try_again())
                .icon(Icon::Refresh)
                .on_press(Message::Search);
            feedback::failed(ui, words::failed(), error, vec![again.into()])
        } else if !self.loaded {
            feedback::loading_tiles(ui, 2, 6)
        } else {
            let columns =
                (((ui.page_width() - self.side_width(env) - 24.0) / 150.0) as usize).max(2);
            self.grid(env, columns)
        };
        // Here and not in the header, so that the model has the whole height beside it
        let toolbar = (self.source != SkinSource::Worn).then(|| self.toolbar(env));
        let list = column![toolbar, body].spacing(16);
        let list = scroll(ui, container(list).padding(iced::Padding::ZERO.right(12)))
            .width(Fill)
            .height(Fill);
        let page = row![list, self.side(env)].spacing(16).height(Fill);
        column![banner, page].spacing(16).into()
    }

    fn dialog<'a>(&'a self, env: &'a Env) -> Option<Dialog<'a, Message>> {
        let ui = &env.ui;
        let cancel = text_button(ui, strings::cancel()).on_press(Message::Close);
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
                        labelled(ui, words::file(), input, Some(words::file_help()), None),
                        found
                    ]
                    .spacing(10);
                    let button: Element<'a, Message> = if matches!(checked, Some(Ok(_))) {
                        submit(words::upload_button(), true).into()
                    } else {
                        text_button(ui, words::check())
                            .primary()
                            .on_press(Message::Check)
                            .into()
                    };
                    (words::upload(), body.into(), button)
                }
                Window::Download { path, convert, .. } => {
                    let input =
                        field(ui, PATH, "", path, false, Message::Path).on_submit(Message::Submit);
                    let body = column![
                        labelled(ui, words::save_as(), input, None, None),
                        check(ui, words::convert(), *convert, Message::Convert)
                    ]
                    .spacing(10);
                    let ready = !path.trim().is_empty();
                    (
                        words::download(),
                        body.into(),
                        submit(words::save(), ready).into(),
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
                        (false, Segment::Word(words::classic())),
                        (true, Segment::Word(words::slim())),
                    ];
                    let body = column![
                        labelled(ui, words::name(), name, None, None),
                        labelled(ui, words::description(), about, None, None),
                        labelled(ui, words::tags(), tags, Some(words::tags_help()), None),
                        labelled(ui, words::kind(), kind, None, None),
                        labelled(
                            ui,
                            words::model(),
                            segments(ui, models, now.slim, Message::Slim),
                            None,
                            None
                        )
                    ]
                    .spacing(10);
                    let ready = !now.name.trim().is_empty();
                    (
                        words::edit_title(),
                        body.into(),
                        submit(words::save(), ready).into(),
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
        let tag = field(
            ui,
            "skin-tag",
            words::tag(),
            &filter.tag,
            false,
            Message::Tag,
        )
        .on_submit(Message::Search)
        .width(150);
        let uploader = field(
            ui,
            "skin-uploader",
            words::uploader(),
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
            (false, Segment::Word(words::best())),
            (true, Segment::Word(words::newest())),
        ];
        let sort = segments(ui, sorts, filter.newest, Message::Newest);
        let sensitive = check(ui, words::sensitive(), filter.sensitive, Message::Sensitive);
        let set = !filter.tag.is_empty()
            || !filter.uploader.is_empty()
            || filter.kind.is_some()
            || filter.model.is_some()
            || filter.color.is_some()
            || filter.newest
            || filter.sensitive;
        let clear = set.then(|| {
            text_button(ui, words::clear())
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

    fn side_width(&self, env: &Env) -> f32 {
        (env.ui.page_width() * 0.4).clamp(260.0, 400.0)
    }

    /// The choice of the site account, when there is more than one.
    fn chooser<'a>(&'a self, env: &'a Env) -> Option<Element<'a, Message>> {
        if self.sites.names.len() < 2 {
            return None;
        }
        let names = self.sites.names.iter().cloned();
        let options: Vec<SiteChoice> = names.map(|n| SiteChoice(Some(n))).collect();
        let chosen = self.account.clone().or_else(|| self.sites.current.clone());
        Some(
            row![
                env.ui.small(words::account()),
                select(&env.ui, options, Some(SiteChoice(chosen)), |c| {
                    Message::Account(c.0)
                })
            ]
            .spacing(8)
            .align_y(Center)
            .into(),
        )
    }

    fn figure<'a>(&self, env: &'a Env, row: &SkinRow, height: f32) -> Element<'a, Message> {
        let ui = &env.ui;
        let picture = self.picture(row);
        let content: Element<'a, Message> = match picture.and_then(|s| env.images.get(&s)) {
            Some(picture) => iced::widget::image(picture.handle.clone())
                .width(Fill)
                .height(height)
                .content_fit(ContentFit::Contain)
                .into(),
            None => icon(Icon::Shirt, 40.0, ui.c.text_quiet).into(),
        };
        container(content).center_x(Fill).center_y(height).into()
    }

    /// The large model, which is turned with the mouse.
    fn stage<'a>(&'a self, env: &'a Env) -> Element<'a, Message> {
        let ui = &env.ui;
        let content: Element<'a, Message> = match self.model(env) {
            Some(handle) => iced::widget::image(handle)
                .width(Fill)
                .height(Fill)
                .content_fit(ContentFit::Contain)
                .filter_method(FilterMethod::Linear)
                .into(),
            None => icon(Icon::Shirt, 64.0, ui.c.text_quiet).into(),
        };
        let cursor = if self.held {
            mouse::Interaction::Grabbing
        } else {
            mouse::Interaction::Grab
        };
        mouse_area(container(content).center_x(Fill).center_y(Fill))
            .on_press(Message::Grab)
            .on_release(Message::Release)
            .on_exit(Message::Release)
            .on_move(Message::Drag)
            .on_scroll(|delta| {
                Message::Zoom(match delta {
                    mouse::ScrollDelta::Lines { y, .. } => y,
                    mouse::ScrollDelta::Pixels { y, .. } => y / 40.0,
                })
            })
            .interaction(cursor)
            .into()
    }

    fn grid<'a>(&'a self, env: &'a Env, columns: usize) -> Element<'a, Message> {
        let ui = &env.ui;
        if self.rows.is_empty() {
            return feedback::empty(
                ui,
                block("chest"),
                words::none(),
                words::none_text(),
                vec![],
            );
        }
        let worn = self.me.as_ref().and_then(Me::worn_id);
        let chosen = self.chosen.as_ref().map(|c| c.id);
        let cards = self.rows.iter().map(|row_| {
            let mark =
                (worn == Some(row_.id)).then(|| badge(ui, Some(ui.c.success), None, words::worn()));
            // Over the picture: beside the number there is no room for longer words
            let picture = iced::widget::stack![self.figure(env, row_, 200.0), mark];
            let line = ui.small(format!("#{}", row_.id));
            let content = column![picture, line].spacing(8);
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
                turn(
                    words::previous(),
                    self.page.saturating_sub(1),
                    self.page > 1
                ),
                ui.small(words::page(self.page, self.pages)),
                turn(words::next(), self.page + 1, self.page < self.pages)
            ]
            .spacing(12)
            .align_y(Center)
        });
        column![
            tiles(ui, columns, cards),
            pager,
            ui.small(words::no_name_search()).color(ui.c.text_quiet)
        ]
        .spacing(12)
        .into()
    }

    /// The model and, under it, what is known about its skin.
    fn side<'a>(&'a self, env: &'a Env) -> Element<'a, Message> {
        let ui = &env.ui;
        let outer = check(ui, words::outer(), !self.inner, Message::Outer);
        // There is no room for it beside the switch in a narrow window
        let foot = (self.side_width(env) > 330.0).then(|| {
            let hint = ui.small(words::drag()).color(ui.c.text_quiet);
            hint.width(Fill).align_x(iced::alignment::Horizontal::Right)
        });
        let about = (env.ui.window.height * 0.22).clamp(120.0, 280.0);
        let about = container(scroll(
            ui,
            container(self.about(env)).padding(iced::Padding::ZERO.right(10)),
        ))
        .max_height(about);
        let content = column![
            self.stage(env),
            row![outer, foot].spacing(20).align_y(Center),
            about
        ]
        .spacing(10);
        container(card(ui, content))
            .width(self.side_width(env))
            .height(Fill)
            .into()
    }

    fn about<'a>(&'a self, env: &'a Env) -> Element<'a, Message> {
        let ui = &env.ui;
        let Some(skin) = &self.chosen else {
            let worn = self.worn_skin().map(|skin| {
                column![
                    ui.heading(
                        format!("{} · #{}", words::worn_now(), skin.id),
                        crate::gui::theme::LG
                    ),
                    text_button(ui, words::take_off()).on_press(Message::AskTakeOff)
                ]
                .spacing(8)
            });
            return column![worn, ui.muted(words::choose())].spacing(10).into();
        };
        let id = skin.id;
        let detail = self.detail.as_ref().and_then(|d| d.as_ref().ok());
        let problem = self.detail.as_ref().and_then(|d| d.as_ref().err());
        let title = detail
            .map(|d| d.name.as_str())
            .filter(|n| !n.is_empty())
            .map_or_else(|| format!("#{id}"), str::to_string);
        let model = if skin.slim {
            words::slim()
        } else {
            words::classic()
        };
        let (wearers, views) = (skin.wearers.to_string(), skin.views.to_string());
        let tags = skin.tags.join(", ");
        let mut facts = vec![
            (words::model(), model.to_string()),
            (words::worn_by(), wearers),
            (words::views(), views),
            (words::tags(), tags),
        ];
        if let Some(detail) = detail {
            facts.push((words::by(), detail.uploader.clone()));
            if let Some(kind) = detail.kind {
                facts.push((words::kind(), kind.name().into()));
            }
            if !detail.description.is_empty() {
                facts.push((words::description(), detail.description.clone()));
            }
        }
        let facts = column(facts.into_iter().map(|(name, value)| {
            row![
                container(ui.small(name).color(ui.c.text_quiet)).width(128),
                ui.small(value).width(Fill)
            ]
            .spacing(8)
            .into()
        }))
        .spacing(6);
        let worn = self.me.as_ref().and_then(Me::worn_id) == Some(id);
        let own = self.source == SkinSource::Mine
            || self
                .me
                .as_ref()
                .zip(detail)
                .is_some_and(|(me, d)| me.nickname == d.uploader);
        let wear: Element<'a, Message> = if worn {
            text_button(ui, words::take_off())
                .on_press(Message::AskTakeOff)
                .into()
        } else {
            text_button(ui, words::wear())
                .icon(Icon::Shirt)
                .primary()
                .on_press_maybe(self.signed.then_some(Message::AskWear(id)))
                .into()
        };
        let mut actions = vec![
            wear,
            text_button(ui, words::download())
                .icon(Icon::Download)
                .on_press(Message::Download(id))
                .into(),
        ];
        if own && self.signed {
            actions.push(
                text_button(ui, words::edit())
                    .icon(Icon::Edit)
                    .on_press_maybe(detail.map(|_| Message::Edit(id)))
                    .into(),
            );
            actions.push(
                text_button(ui, words::delete())
                    .icon(Icon::Trash)
                    .ghost()
                    .on_press(Message::AskDelete(id))
                    .into(),
            );
        }
        column![
            ui.heading(title, crate::gui::theme::LG),
            row(actions).spacing(8).wrap(),
            problem.map(|e| ui.small(e.as_str()).color(ui.c.error.text)),
            facts
        ]
        .spacing(10)
        .into()
    }

    fn forget_account(&mut self) {
        (self.signed, self.me) = (false, None);
        (self.chosen, self.detail, self.window) = (None, None, None);
        self.rows.clear();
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
            worn: self.rows.get(1).map(|r| (**r).clone()),
        });
        self.sites = SiteAccounts {
            names: vec!["miralind".into(), "kestrel".into()],
            current: Some("miralind".into()),
            ..SiteAccounts::default()
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers_about_another_account_are_dropped() {
        let bench = crate::gui::tests::Bench::new("{}");
        let env = &bench.app.env;
        let mut page = Skins::default();
        let _ = page.update(Message::Account(Some("kestrel".into())), env);
        let late = Message::Me(page.asked_me - 1, Some(Me::default()));
        let _ = page.update(late, env);
        assert!(page.me.is_none() && !page.signed);
        let _ = page.update(Message::Me(page.asked_me, Some(Me::default())), env);
        assert!(page.me.is_some() && page.signed);
    }

    #[test]
    fn a_drag_turns_the_model_and_the_tilt_is_limited() {
        let bench = crate::gui::tests::Bench::new("{}");
        let env = &bench.app.env;
        let mut page = Skins::default();
        let before = page.view_of_model();
        let _ = page.update(Message::Drag(Point::new(0.0, 0.0)), env);
        let _ = page.update(Message::Drag(Point::new(10.0, 0.0)), env);
        assert_eq!(page.view_of_model(), before);
        let _ = page.update(Message::Grab, env);
        let _ = page.update(Message::Drag(Point::new(40.0, 900.0)), env);
        let view = page.view_of_model();
        assert!(view.yaw > before.yaw);
        assert_eq!(view.pitch, skin3d::MAX_PITCH);
    }

    /// The window shows the last picture while the next one is drawn, one at a time.
    #[test]
    fn the_model_is_turned_in_the_background() {
        let mut bench = crate::gui::tests::Bench::new("{}");
        let icon = Source::Skin {
            url: "https://example.org/skin.png".into(),
            slim: false,
            outer: true,
        };
        let row = SkinRow {
            id: 1,
            icon: Some(icon),
            ..SkinRow::default()
        };
        let (texture, _) = Skins::texture(&row).unwrap();
        let skin = image::RgbaImage::from_pixel(64, 64, image::Rgba([90, 90, 90, 255]));
        bench.app.env.images.put(texture, &skin);
        let env = &bench.app.env;
        let mut page = Skins {
            chosen: Some(Arc::new(row)),
            ..Skins::default()
        };
        let first = page.model(env).unwrap();
        let _ = page.update(Message::Drag(Point::new(0.0, 0.0)), env);
        let _ = page.update(Message::Grab, env);
        assert!(!page.drawing);
        let _ = page.update(Message::Drag(Point::new(9.0, 0.0)), env);
        assert!(page.drawing);
        let asked = page.wanted().unwrap();
        assert_eq!(asked.quality, Quality::Quick);
        let _ = page.update(Message::Drag(Point::new(30.0, 0.0)), env);
        assert_eq!(page.model(env).unwrap().id(), first.id());
        // The mouse went on: the next one is drawn at once
        let second = asked.draw(&skin).unwrap();
        let done = Message::Turned(Box::new(asked), Some(second.clone()));
        let _ = page.update(done, env);
        assert_eq!(page.model(env).unwrap().id(), second.id());
        assert!(page.drawing);
        // Let go, it is drawn once more, with smooth edges
        let last = page.wanted().unwrap();
        let _ = page.update(Message::Release, env);
        let handle = last.draw(&skin);
        let _ = page.update(Message::Turned(Box::new(last), handle), env);
        assert!(page.drawing);
        let smooth = page.wanted().unwrap();
        assert_eq!(smooth.quality, Quality::Smooth);
        let handle = smooth.draw(&skin);
        let _ = page.update(Message::Turned(Box::new(smooth), handle), env);
        assert!(!page.drawing);
    }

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
