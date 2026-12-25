//! What is done with the instance as a whole: copy, rename, export, delete, its
//! menu entries, and its settings as text.

use std::path::PathBuf;

use iced::Center;
use iced::widget::{column, container, row};
use rmlib::extra::instances::{ExportOptions, validate_name};

use super::load::Data;
use super::{InstancePage, Message as Page, Open, form, pack, snapshots};
use crate::gui::effect::{Do, Effect};
use crate::gui::icons::Icon;
use crate::gui::pages::Env;
use crate::gui::pick::{self, Ask};
use crate::gui::route::{Route, Section};
use crate::gui::strings::path as paths;
use crate::gui::strings::{self, instance as words};
use crate::gui::tasks::{Changed, Job};
use crate::gui::widgets::Element;
use crate::gui::widgets::button::text_button;
use crate::gui::widgets::dialog::{Confirm, Dialog};
use crate::gui::widgets::input::{self, Segment, check, labelled, segments};
use crate::gui::widgets::menu::Item;
use crate::gui::widgets::path::{self, Act};
use crate::shared::text::sanitize;
use crate::shared::{error, file_name};

const NAME: &str = "instance-name";
const FILE: &str = "instance-export-file";

#[derive(Debug)]
pub(super) enum Dialogs {
    /// A copy, or the same instance under another name.
    Name {
        rename: bool,
        name: String,
        wrong: Option<String>,
    },
    Export {
        file: String,
        version: String,
        servers: bool,
        more: String,
        wrong: Option<&'static str>,
    },
    Show {
        json: bool,
    },
}

#[derive(Clone, Debug)]
pub enum Message {
    AskCopy,
    AskRename,
    Name(String),
    Submit,
    AskExport,
    File(String),
    BrowseFile,
    PickedFile(crate::gui::pick::Picked),
    PackVersion(String),
    Servers(bool),
    More(String),
    Export,
    /// Whether on the desktop as well.
    Shortcut(bool),
    RemoveShortcut,
    AskDelete,
    Delete,
    Show,
    Json(bool),
}

/// The menu of the header.
pub(super) fn items<'a>(data: &Data) -> Vec<Item<'a, Page>> {
    let action = |message| Page::Actions(message);
    let mut items = vec![
        Item::Do(
            Icon::FolderOpen,
            strings::open_folder(),
            Page::Folder(data.instance.dir.clone()),
        ),
        Item::Do(
            Icon::Copy,
            paths::copy(),
            Page::Path(Act::Copy(data.instance.dir.clone())),
        ),
        Item::Do(Icon::Copy, words::copy(), action(Message::AskCopy)),
        Item::Do(Icon::Edit, words::rename(), action(Message::AskRename)),
        Item::Do(
            Icon::Snapshot,
            words::take(),
            Page::Snapshots(snapshots::Message::AskTake),
        ),
        Item::Do(
            Icon::Undo,
            words::roll_back(),
            Page::Snapshots(snapshots::Message::AskRollback(None)),
        ),
        Item::Do(Icon::Export, words::export(), action(Message::AskExport)),
        Item::Line,
    ];
    if data.from_pack {
        let ask = |repair| Page::Pack(pack::Message::Ask(repair));
        items.extend([
            Item::Do(Icon::Download, words::pack_update(), ask(false)),
            Item::Do(Icon::Refresh, words::pack_repair(), ask(true)),
            Item::Line,
        ]);
    }
    if cfg!(any(windows, all(unix, not(target_os = "macos")))) {
        items.extend([
            Item::Do(
                Icon::Pin,
                words::shortcut_add(),
                action(Message::Shortcut(false)),
            ),
            Item::Do(
                Icon::External,
                words::shortcut_desktop(),
                action(Message::Shortcut(true)),
            ),
            Item::Do(
                Icon::Close,
                words::shortcut_remove(),
                action(Message::RemoveShortcut),
            ),
            Item::Line,
        ]);
    }
    items.push(Item::Danger(
        Icon::Trash,
        words::delete(),
        action(Message::AskDelete),
    ));
    items
}

impl InstancePage {
    pub(super) fn actions_update(&mut self, message: Message, env: &Env) -> Effect<Page> {
        self.menu = None;
        match message {
            Message::AskCopy | Message::AskRename => {
                let rename = matches!(message, Message::AskRename);
                if rename && let Some(refused) = self.refused(env) {
                    return refused;
                }
                let name = if rename {
                    self.name.clone()
                } else {
                    format!("{} copy", self.name)
                };
                self.open = Some(Open::Actions(Dialogs::Name {
                    rename,
                    name,
                    wrong: None,
                }));
                return Self::focus(NAME);
            }
            Message::Name(text) => {
                if let Some(Open::Actions(Dialogs::Name { name, wrong, .. })) = &mut self.open {
                    (*name, *wrong) = (text, None);
                }
            }
            Message::Submit => return self.name_given(env),
            Message::AskExport => {
                let Some(data) = &self.data else {
                    return Effect::none();
                };
                let home = musutils::fs::expand("~");
                let file = home.join(format!("{}.mrpack", self.name));
                let version = data.instance.pack.as_ref().map(|p| p.version.clone());
                self.open = Some(Open::Actions(Dialogs::Export {
                    file: file.display().to_string(),
                    version: version.unwrap_or_else(|| "1.0.0".into()),
                    servers: false,
                    more: String::new(),
                    wrong: None,
                }));
                return Self::focus(FILE);
            }
            Message::BrowseFile => {
                if let Some(Open::Actions(Dialogs::Export { file, .. })) = &self.open {
                    let name = format!("{}.mrpack", self.name);
                    let ask = Ask::save(words::export_file(), name)
                        .filter((paths::archives(), &["mrpack"]))
                        .from(file);
                    return pick::ask(env, ask, |picked| {
                        Page::Actions(Message::PickedFile(picked))
                    });
                }
            }
            Message::PickedFile(picked) => {
                return pick::then(picked, |path| self.actions_update(Message::File(path), env));
            }
            Message::File(text) => {
                if let Some(Open::Actions(Dialogs::Export { file, wrong, .. })) = &mut self.open {
                    (*file, *wrong) = (text, None);
                }
            }
            Message::PackVersion(text) => {
                if let Some(Open::Actions(Dialogs::Export { version, .. })) = &mut self.open {
                    *version = text;
                }
            }
            Message::Servers(on) => {
                if let Some(Open::Actions(Dialogs::Export { servers, .. })) = &mut self.open {
                    *servers = on;
                }
            }
            Message::More(text) => {
                if let Some(Open::Actions(Dialogs::Export { more, .. })) = &mut self.open {
                    *more = text;
                }
            }
            Message::Export => return self.export(env),
            Message::Shortcut(desktop) => {
                let (name, instances) = (self.name.clone(), env.instances());
                let title = format!("{} {}", words::shortcut_add(), sanitize(&name));
                let work = move || {
                    let launcher = std::env::current_exe().map_err(error)?;
                    instances()?
                        .create_shortcut(&name, &launcher, desktop)
                        .map_err(error)?;
                    Ok("added to the application menu".into())
                };
                return Do::Start(Job::files(title, Changed::Library, work)).into();
            }
            Message::RemoveShortcut => {
                let (name, instances) = (self.name.clone(), env.instances());
                let title = format!("{} {}", words::shortcut_remove(), sanitize(&name));
                let work = move || {
                    let removed = instances()?.remove_shortcut(&name).map_err(error)?;
                    Ok(if removed.is_empty() {
                        "no menu entry to remove".into()
                    } else {
                        "menu entry removed".into()
                    })
                };
                return Do::Start(Job::files(title, Changed::Library, work)).into();
            }
            Message::AskDelete => {
                if let Some(refused) = self.refused(env) {
                    return refused;
                }
                let name = sanitize(&self.name);
                return Do::Confirm(Confirm {
                    title: strings::delete_what(&name),
                    text: words::delete_text().into(),
                    button: strings::delete_instance(),
                    danger: true,
                    word: Some(name),
                    yes: Page::Actions(Message::Delete),
                })
                .into();
            }
            Message::Delete => {
                if let Some(refused) = self.refused(env) {
                    return refused;
                }
                let name = self.name.clone();
                let title = strings::deleting(&sanitize(&name));
                let effect = self.job(env, title, move |instances| {
                    instances.delete(&name).map_err(error)?;
                    Ok(strings::deleted(&sanitize(&name)))
                });
                return effect.and(Do::Go(Route::Section(Section::Library)));
            }
            Message::Show => self.open = Some(Open::Actions(Dialogs::Show { json: false })),
            Message::Json(on) => self.open = Some(Open::Actions(Dialogs::Show { json: on })),
        }
        Effect::none()
    }

    fn name_given(&mut self, env: &Env) -> Effect<Page> {
        let Some(data) = &self.data else {
            return Effect::none();
        };
        let Some(Open::Actions(Dialogs::Name {
            rename,
            name,
            wrong,
        })) = &mut self.open
        else {
            return Effect::none();
        };
        let (rename, new) = (*rename, name.trim().to_string());
        let old = self.name.clone();
        let taken = data.names.iter().any(|other| {
            // A change of case only is allowed for the instance itself
            other.to_lowercase() == new.to_lowercase() && !(rename && *other == old && new != old)
        });
        *wrong = if new.is_empty() {
            Some(words::name_none().into())
        } else if taken {
            Some(words::name_taken().into())
        } else {
            validate_name(&new).err().map(error)
        };
        if wrong.is_some() {
            return Effect::none();
        }
        if rename {
            let title = format!("{} {}", words::rename_go(), sanitize(&old));
            self.renaming = Some(new.clone());
            self.job(env, title, move |instances| {
                let done = instances.rename(&old, &new).map_err(error)?;
                let mut text = format!("renamed to {}", sanitize(&new));
                if let Some(e) = done.shortcut_error {
                    text.push_str(&format!("; its menu entry is old: {}", error(e)));
                }
                Ok(text)
            })
        } else {
            let title = format!("{} {}", words::copy_go(), sanitize(&old));
            let instances = env.instances();
            self.open = None;
            let work = move || {
                instances()?.clone_instance(&old, &new).map_err(error)?;
                Ok(format!("copied to {}", sanitize(&new)))
            };
            Do::Start(Job::files(title, Changed::Library, work)).into()
        }
    }

    fn export(&mut self, env: &Env) -> Effect<Page> {
        let Some(Open::Actions(Dialogs::Export {
            file,
            version,
            servers,
            more,
            wrong,
        })) = &mut self.open
        else {
            return Effect::none();
        };
        let output = musutils::fs::expand(file.trim());
        if !super::super::is_full(file) {
            *wrong = Some(words::file_relative());
            return Effect::none();
        }
        let mut options = ExportOptions::default();
        options.version = Some(version.trim().to_string()).filter(|v| !v.is_empty());
        options.include = more
            .split(',')
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .map(PathBuf::from)
            .collect();
        if *servers {
            options.include.push("servers.dat".into());
        }
        let (name, instances) = (self.name.clone(), env.instances());
        let title = format!("{} {}", words::export_go(), sanitize(&name));
        self.open = None;
        let job = Job::online(title, Changed::Library, move |progress| async move {
            // Nothing of the user is written over
            if output.symlink_metadata().is_ok() {
                return Err(words::file_exists().into());
            }
            progress.stage("Looking up mods on Modrinth");
            let report = instances()?
                .export_mrpack(&name, &output, &options)
                .await
                .map_err(error)?;
            let skipped: Vec<String> = report.skipped.iter().map(|p| file_name(p)).collect();
            Ok(words::exported(
                &file_name(&report.path),
                report.linked,
                report.overrides,
                &skipped,
            ))
        });
        Do::Start(job).into()
    }
}

/// The settings and what was played, as `rml instance show` tells them.
fn shown(data: &Data, json: bool) -> String {
    let mut value = crate::cli::commands::instance::json(&data.instance);
    if let Some(keep) = data.keep {
        value["config"]["backup_worlds"] = keep.into();
    }
    if let Some(icon) = &data.icon {
        value["config"]["icon"] = icon.clone().into();
    }
    if let Ok(stored) = &data.settings {
        if let Some(wrapper) = &stored.wrapper {
            value["config"]["wrapper"] = wrapper.clone().into();
        }
        if !stored.env.is_empty() {
            value["config"]["env"] = serde_json::json!(stored.env);
        }
        if let Some(window) = stored.window {
            value["config"]["window"] = format!("{}x{}", window.width, window.height).into();
        }
    }
    value["playtime"] = crate::cli::commands::instance::playtime::json(&data.playtime);
    let text = if json {
        serde_json::to_string_pretty(&value).unwrap_or_default()
    } else {
        let mut lines = vec![
            format!("name: {}", data.instance.name),
            format!("path: {}", data.instance.dir.display()),
        ];
        for group in ["config", "playtime"] {
            for (key, value) in value[group].as_object().into_iter().flatten() {
                match value {
                    serde_json::Value::Null => {}
                    serde_json::Value::String(text) => lines.push(format!("{key}: {text}")),
                    other => lines.push(format!("{key}: {other}")),
                }
            }
        }
        lines.join("\n")
    };
    let lines: Vec<&str> = text.lines().collect();
    crate::shared::text::clean_lines(&lines.join("\n")).join("\n")
}

pub(super) fn dialog<'a>(env: &'a Env, data: &'a Data, open: &'a Dialogs) -> Dialog<'a, Page> {
    let ui = &env.ui;
    let message = Page::Actions;
    match open {
        Dialogs::Name {
            rename,
            name,
            wrong,
        } => {
            let field = input::field(ui, NAME, "", name, wrong.is_some(), |t| {
                Page::Actions(Message::Name(t))
            })
            .on_submit(Page::Actions(Message::Submit));
            let (title, label, help, button) = if *rename {
                (
                    words::rename_title(),
                    words::new_name(),
                    words::rename_help(),
                    words::rename_go(),
                )
            } else {
                (
                    words::copy_title(),
                    words::copy_name(),
                    words::copy_help(),
                    words::copy_go(),
                )
            };
            let body = labelled(ui, label, field, Some(help), wrong.as_deref());
            let go = (button, false, message(Message::Submit));
            form(env, title, body, Some(go))
        }
        Dialogs::Export {
            file,
            version,
            servers,
            more,
            wrong,
        } => {
            let file = input::field(ui, FILE, "", file, wrong.is_some(), |t| {
                Page::Actions(Message::File(t))
            })
            .font(ui.fonts.mono);
            let version = input::field(ui, NAME, "1.0.0", version, false, |t| {
                Page::Actions(Message::PackVersion(t))
            });
            let more = input::field(
                ui,
                "instance-export-more",
                "config-notes.txt",
                more,
                false,
                |t| Page::Actions(Message::More(t)),
            )
            .font(ui.fonts.mono);
            let body = column![
                labelled(
                    ui,
                    words::export_file(),
                    path::with_browse(ui, file, Page::Actions(Message::BrowseFile)),
                    None,
                    *wrong
                ),
                labelled(ui, words::pack_version(), version, None, None),
                check(
                    ui,
                    "Include the server list (servers.dat)",
                    *servers,
                    |on| { Page::Actions(Message::Servers(on)) }
                ),
                labelled(
                    ui,
                    words::include(),
                    more,
                    Some(words::include_help()),
                    None
                ),
                ui.muted(words::export_note()),
            ]
            .spacing(12);
            let go = (words::export_go(), false, message(Message::Export));
            form(env, words::export_title(), body, Some(go))
        }
        Dialogs::Show { json } => {
            let choices = [
                (false, Segment::Word(words::text())),
                (true, Segment::Word(words::json())),
            ];
            let choose = segments(ui, choices, *json, |on| Page::Actions(Message::Json(on)));
            let text = shown(data, *json);
            let copy = text_button(ui, words::copy_clipboard())
                .small()
                .icon(Icon::Copy)
                .on_press(Page::Copy(text.clone()));
            let top: Element<'a, Page> =
                row![choose, iced::widget::space().width(iced::Fill), copy]
                    .align_y(Center)
                    .into();
            let background = ui.c.sunken;
            let text = container(ui.text(text).font(ui.fonts.mono).size(ui.sm()))
                .width(iced::Fill)
                .padding(12)
                .style(move |_| container::Style::default().background(background));
            let body = column![top, text].spacing(12);
            form(env, words::show_title(), body, None)
        }
    }
}
