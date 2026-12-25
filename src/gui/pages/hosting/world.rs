//! The tab World: backups and data packs.

use iced::widget::{column, row};
use iced::{Center, Fill, Task};
use rmlib::extra::modrinth::{InstallParams, install};
use rmlib::extra::server::{SAVE_TIMEOUT, Servers};

use super::server::{Message as Page, ServerPage};
use super::{Row, background, servers};
use crate::gui::effect::{Do, Effect};
use crate::gui::icons::Icon;
use crate::gui::pages::Env;
use crate::gui::pick::{self, Ask};
use crate::gui::strings::hosting as words;
use crate::gui::strings::path as paths;
use crate::gui::strings::size;
use crate::gui::tasks::{Changed, Job};
use crate::gui::widgets::Element;
use crate::gui::widgets::button::text_button;
use crate::gui::widgets::clamp::clamp;
use crate::gui::widgets::data::{columns, list, section};
use crate::gui::widgets::dialog::Confirm;
use crate::gui::widgets::feedback::Kind;
use crate::gui::widgets::input::{self, switch};
use crate::gui::widgets::path;
use crate::gui::widgets::tiles::tiles;
use crate::shared::text::{clean, sanitize};
use crate::shared::{Outcome, date_of, error};

#[derive(Debug)]
pub struct Backup {
    id: String,
    note: String,
}

#[derive(Debug)]
pub struct World {
    backups: Outcome<Vec<Backup>>,
    /// `None` if the version has none.
    packs: Option<Outcome<Vec<(String, bool)>>>,
    /// The folder of the data packs, in the folder of the world.
    datapacks: Option<std::path::PathBuf>,
}

pub(super) fn read(servers: &Servers, name: &str) -> World {
    let backups = servers.backups(name).map_err(error).map(|all| {
        all.iter()
            .map(|b| Backup {
                id: sanitize(&b.id),
                note: format!(
                    "{} · {} · {}",
                    date_of(b.created),
                    b.reason.as_str(),
                    size(b.size)
                ),
            })
            .collect()
    });
    let packs = match servers.get(name) {
        Ok(server) if server.check_datapacks().is_ok() => {
            Some(server.datapacks().map_err(error).map(|packs| {
                packs
                    .iter()
                    // A name that cannot be shown as it is cannot be named back
                    .filter(|p| sanitize(&p.name) == p.name)
                    .map(|p| (p.name.clone(), p.enabled))
                    .collect()
            }))
        }
        _ => None,
    };
    let server = servers.get(name).ok();
    let datapacks = server.and_then(|s| s.datapacks_dir().ok());
    World {
        backups,
        packs,
        datapacks,
    }
}

#[derive(Default)]
pub struct State {
    keep: String,
    pack: String,
}

#[derive(Clone, Debug)]
pub enum Message {
    Keep(String),
    AskBackup,
    Backup(Option<u32>),
    AskRestore(String),
    Restore(String),
    PackPath(String),
    BrowsePack,
    PickedPack(crate::gui::pick::Picked),
    AddPack,
    SetPack(String, bool),
    AskRemovePack(String),
    RemovePack(String),
    Reload,
    Reloaded(Outcome<()>),
}

async fn add_pack(servers: Servers, name: String, pack: String) -> Outcome<String> {
    let server = servers.get(&name).map_err(error)?;
    if pack.ends_with(".zip") || pack.contains(std::path::is_separator) {
        let added =
            tokio::task::spawn_blocking(move || server.add_datapack(&musutils::fs::expand(&pack)));
        let added = added.await.map_err(error)?.map_err(error)?;
        return Ok(words::added(&sanitize(&added.name)));
    }
    let world = server.world().map_err(error)?;
    let params = InstallParams {
        minecraft_version: Some(server.config.version_id.clone()),
        ..InstallParams::default()
    };
    let done = install::install_datapack_into(&pack, &world, &params)
        .await
        .map_err(error)?;
    let names: Vec<String> = done
        .installed
        .iter()
        .map(|f| sanitize(&f.filename))
        .collect();
    Ok(words::added(&names.join(", ")))
}

impl ServerPage {
    pub(super) fn world_update(&mut self, message: Message, env: &Env) -> Effect<Page> {
        let name = self.name.clone();
        let page = Page::World;
        match message {
            Message::Keep(text) => self.world.keep = text,
            Message::AskBackup => {
                let keep = self.world.keep.trim();
                let keep = match keep.parse::<u32>() {
                    _ if keep.is_empty() => None,
                    Ok(n) if n > 0 => Some(n),
                    _ => return Effect::toast(Kind::Warning, words::bad_keep()),
                };
                return match keep {
                    None => self.world_update(Message::Backup(None), env),
                    Some(n) => Do::Confirm(Confirm {
                        title: words::prune_title().into(),
                        text: words::prune_text(n),
                        button: words::prune_button(),
                        danger: true,
                        word: None,
                        yes: page(Message::Backup(Some(n))),
                    })
                    .into(),
                };
            }
            Message::Backup(keep) => {
                let servers = servers(env);
                let title = words::backing_up(&name);
                let job = Job::files(title, Changed::Servers, move || {
                    let made = servers()?
                        .backup(&name, keep, SAVE_TIMEOUT)
                        .map_err(error)?;
                    Ok(words::backed_up(&clean(&made.backup.id), made.removed))
                });
                return Do::Start(job).into();
            }
            Message::AskRestore(id) => {
                if let Some(refused) = self.refused() {
                    return refused;
                }
                return Do::Confirm(Confirm {
                    title: words::restore_what(&id),
                    text: words::restore_text().into(),
                    button: words::restore_button(),
                    danger: true,
                    word: None,
                    yes: page(Message::Restore(id)),
                })
                .into();
            }
            Message::Restore(id) => {
                if let Some(refused) = self.refused() {
                    return refused;
                }
                let servers = servers(env);
                let title = words::restoring(&name);
                let job = Job::files(title, Changed::Servers, move || {
                    servers()?.restore(&name, Some(&id)).map_err(error)?;
                    Ok(words::restored().into())
                });
                return Do::Start(job).into();
            }
            Message::PackPath(text) => self.world.pack = text,
            Message::BrowsePack => {
                let ask = Ask::file(words::pack_path()).filter((paths::zips(), &["zip"]));
                return pick::ask(env, ask.from(&self.world.pack), |picked| {
                    Page::World(Message::PickedPack(picked))
                });
            }
            Message::PickedPack(picked) => {
                return pick::then(picked, |path| {
                    self.world.pack = path;
                    self.world_update(Message::AddPack, env)
                });
            }
            Message::AddPack => {
                let pack = self.world.pack.trim().to_string();
                if pack.is_empty() {
                    return Effect::none();
                }
                self.world.pack.clear();
                let servers = servers(env);
                let title = words::adding(&sanitize(&pack));
                let job = Job::online(title, Changed::Servers, move |_| async move {
                    add_pack(servers()?, name, pack).await
                })
                .whole();
                return Do::Start(job).into();
            }
            Message::SetPack(pack, on) => {
                let servers = servers(env);
                let title = words::saving(&name);
                let job = Job::files(title, Changed::Servers, move || {
                    let server = servers()?.get(&name).map_err(error)?;
                    server.set_datapack(&pack, on).map_err(error)?;
                    Ok(String::new())
                });
                return Do::Start(job).into();
            }
            Message::AskRemovePack(pack) => {
                return Do::Confirm(Confirm {
                    title: words::delete_file(&pack),
                    text: words::file_text().into(),
                    button: words::delete_file_button(),
                    danger: true,
                    word: None,
                    yes: page(Message::RemovePack(pack)),
                })
                .into();
            }
            Message::RemovePack(pack) => {
                let servers = servers(env);
                let title = words::saving(&name);
                let job = Job::files(title, Changed::Servers, move || {
                    let server = servers()?.get(&name).map_err(error)?;
                    server.remove_datapack(&pack).map_err(error)?;
                    Ok(words::removed().into())
                });
                return Do::Start(job).into();
            }
            Message::Reload => {
                let servers = servers(env);
                return Do::Run(Task::future(async move {
                    let sent = background(move || {
                        let client = servers()?.connect(&name).map_err(error)?;
                        client.send("reload").map(drop).map_err(error)
                    });
                    Page::World(Message::Reloaded(sent.await))
                }))
                .into();
            }
            Message::Reloaded(Ok(())) => return Effect::toast(Kind::Success, words::sent()),
            Message::Reloaded(Err(e)) => return Effect::toast(Kind::Error, e),
        }
        Effect::none()
    }

    pub(super) fn world_view<'a>(
        &'a self,
        env: &'a Env,
        server: &'a Row,
        world: &'a World,
    ) -> Element<'a, Page> {
        let ui = &env.ui;
        let page = Page::World;
        let failed = |e: &'a str| Element::from(ui.muted(e).color(ui.c.error.text));
        let line = |text: Element<'a, Page>, end: Vec<Element<'a, Page>>| {
            Element::from(
                row![
                    iced::widget::container(text).width(Fill),
                    row(end).spacing(8).align_y(Center)
                ]
                .spacing(8)
                .padding([6, 0])
                .align_y(Center),
            )
        };
        let backups: Element<_> = match &world.backups {
            Err(e) => failed(e),
            Ok(all) if all.is_empty() => ui.muted(words::no_backups()).into(),
            Ok(all) => list(
                ui,
                all.iter().map(|b| {
                    let text = column![
                        clamp(ui, b.id.as_str(), 1),
                        ui.small(b.note.as_str()).color(ui.c.text_muted)
                    ];
                    let restore = text_button(ui, words::restore()).small().on_press_maybe(
                        server
                            .off()
                            .then(|| page(Message::AskRestore(b.id.clone()))),
                    );
                    line(text.into(), vec![restore.into()])
                }),
            ),
        };
        let keep = input::field(
            ui,
            "keep",
            words::keep_newest(),
            &self.world.keep,
            false,
            move |t| page(Message::Keep(t)),
        );
        let back = text_button(ui, words::back_up())
            .icon(Icon::Archive)
            .primary()
            .on_press(page(Message::AskBackup));
        let count = world.backups.as_ref().ok().map(Vec::len);
        let stopped = (!server.off()).then(|| ui.small(words::needs_stop()).color(ui.c.text_quiet));
        let backups = column![
            row![keep, back].spacing(8).align_y(Center),
            stopped,
            backups
        ]
        .spacing(8);
        // The world itself is above its data packs
        let open = world.datapacks.as_deref().and_then(std::path::Path::parent);
        let open = open.map(|dir| path::folder(ui, dir, Page::Path));
        let backups = section(ui, words::backups(), count, open, backups);

        let packs: Element<_> = match &world.packs {
            None => ui.muted(words::no_datapacks_here()).into(),
            Some(Err(e)) => failed(e),
            Some(Ok(all)) => {
                let field = input::field(
                    ui,
                    "pack",
                    words::pack_path(),
                    &self.world.pack,
                    false,
                    move |t| page(Message::PackPath(t)),
                )
                .on_submit(page(Message::AddPack));
                let field = path::with_browse(ui, field, page(Message::BrowsePack));
                let add = text_button(ui, words::add())
                    .icon(Icon::Plus)
                    .on_press(page(Message::AddPack));
                let rows: Element<_> = if all.is_empty() {
                    ui.muted(words::no_packs()).into()
                } else {
                    list(
                        ui,
                        all.iter().map(|(pack, on)| {
                            let name = pack.clone();
                            let toggle = switch(ui, words::on(), *on, move |on| {
                                page(Message::SetPack(name.clone(), on))
                            });
                            let remove = crate::gui::widgets::button::icon_button(
                                ui,
                                Icon::Trash,
                                words::delete_file_button(),
                                true,
                                page(Message::AskRemovePack(pack.clone())),
                            );
                            line(clamp(ui, pack.as_str(), 1).into(), vec![toggle, remove])
                        }),
                    )
                };
                let reload = (!server.off()).then(|| {
                    text_button(ui, words::reload())
                        .icon(Icon::Refresh)
                        .small()
                        .on_press(page(Message::Reload))
                });
                column![
                    row![field, add].spacing(8).align_y(Center),
                    ui.small(words::pack_path_help()).color(ui.c.text_quiet),
                    rows,
                    reload
                ]
                .spacing(8)
                .into()
            }
        };
        let open = world.datapacks.as_deref();
        let open = open.map(|dir| path::folder(ui, dir, Page::Path));
        let packs = section(ui, words::datapacks(), None, open, packs);
        tiles(
            ui,
            columns(ui, 380.0).min(2),
            [backups, packs].map(|s| iced::widget::container(s).width(Fill).into()),
        )
    }
}
