//! The file dialog of the system, for every place that asks for a path.

use std::path::{Path, PathBuf};

use iced::Task;

use super::effect::{Do, Effect};
use super::pages::Env;
use super::strings::path as words;
use super::widgets::feedback::Kind;

/// Names of endings, as in `("Archives", &["zip", "mrpack"])`.
pub type Filter = (&'static str, &'static [&'static str]);

#[derive(Clone, Debug, PartialEq, Eq)]
enum What {
    File,
    Folder,
    /// A new file, with the name that is suggested.
    Save(String),
}

#[derive(Clone, Debug)]
pub struct Ask {
    what: What,
    title: &'static str,
    filter: Option<Filter>,
    /// What is typed so far: the picker starts there.
    start: String,
}

impl Ask {
    fn new(what: What, title: &'static str) -> Self {
        Self {
            what,
            title,
            filter: None,
            start: String::new(),
        }
    }

    pub fn file(title: &'static str) -> Self {
        Self::new(What::File, title)
    }

    pub fn folder(title: &'static str) -> Self {
        Self::new(What::Folder, title)
    }

    pub fn save(title: &'static str, name: impl Into<String>) -> Self {
        Self::new(What::Save(name.into()), title)
    }

    pub fn filter(mut self, filter: Filter) -> Self {
        self.filter = Some(filter);
        self
    }

    pub fn from(mut self, typed: &str) -> Self {
        self.start = typed.trim().to_string();
        self
    }
}

/// What was chosen; `None` if the user closed the picker.
pub type Picked = Result<Option<PathBuf>, NoPicker>;

/// The system has no file dialog to show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoPicker;

/// The folder to start in: what is typed, or the closest that is there above it.
fn start_in(typed: &str) -> Option<PathBuf> {
    if typed.is_empty() {
        return None;
    }
    let path = musutils::fs::expand(typed);
    let found = path.ancestors().find(|p| p.is_dir());
    found.filter(|p| p.is_absolute()).map(Path::to_path_buf)
}

/// On Linux the dialog belongs to the desktop portal, or to zenity without it.
/// `rfd` says nothing when both are missing, so look before.
#[cfg(all(unix, not(target_os = "macos")))]
fn there_is_one() -> bool {
    use std::process::{Command, Stdio};
    let portal = Command::new("dbus-send")
        .args([
            "--session",
            "--print-reply",
            "--dest=org.freedesktop.portal.Desktop",
            "/org/freedesktop/portal/desktop",
            "org.freedesktop.DBus.Properties.Get",
            "string:org.freedesktop.portal.FileChooser",
            "string:version",
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    match portal {
        Ok(status) if status.success() => true,
        // Without the tool nothing can be said: try
        Err(_) => true,
        Ok(_) => std::env::var_os("PATH")
            .is_some_and(|all| std::env::split_paths(&all).any(|d| d.join("zenity").is_file())),
    }
}

#[cfg(not(all(unix, not(target_os = "macos"))))]
fn there_is_one() -> bool {
    true
}

async fn show(ask: Ask) -> Picked {
    if !tokio::task::spawn_blocking(there_is_one)
        .await
        .unwrap_or(false)
    {
        return Err(NoPicker);
    }
    let mut dialog = rfd::AsyncFileDialog::new().set_title(ask.title);
    if let Some((name, endings)) = ask.filter {
        dialog = dialog.add_filter(name, endings);
    }
    if let Some(dir) = start_in(&ask.start) {
        dialog = dialog.set_directory(dir);
    }
    let chosen = match ask.what {
        What::File => dialog.pick_file().await,
        What::Folder => dialog.pick_folder().await,
        What::Save(name) => dialog.set_file_name(name).save_file().await,
    };
    Ok(chosen.map(|file| file.path().to_path_buf()))
}

/// Opens the picker and sends the page what was chosen. Tests open none.
pub fn ask<M: Send + 'static>(
    env: &Env,
    ask: Ask,
    done: impl FnOnce(Picked) -> M + Send + 'static,
) -> Effect<M> {
    if env.fixed.is_some() {
        return Effect::none();
    }
    Do::Run(Task::future(async move { done(show(ask).await) })).into()
}

/// Goes on with what was chosen, or says that there is no picker.
pub fn then<M: Send + 'static>(
    picked: Picked,
    with: impl FnOnce(String) -> Effect<M>,
) -> Effect<M> {
    match picked {
        Ok(Some(path)) => with(path.display().to_string()),
        Ok(None) => Effect::none(),
        Err(NoPicker) => Effect::toast(Kind::Warning, words::no_picker()),
    }
}
