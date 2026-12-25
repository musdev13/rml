//! Mods, packs, shaders, worlds, servers and screenshots of a game directory: what
//! only the terminal does with them; the rest is in [`crate::shared::content`].

#[cfg(all(feature = "server", feature = "resman-plugins"))]
use std::path::Path;
#[cfg(feature = "resman-worlds")]
use std::path::PathBuf;

#[cfg(feature = "resman-worlds")]
use super::super::app::BackupRow;
#[cfg(all(feature = "server", feature = "resman-plugins"))]
use super::super::app::ContentRow;
#[cfg(any(
    feature = "resman-worlds",
    all(feature = "server", feature = "resman-plugins")
))]
use super::super::app::Outcome;
#[cfg(any(
    feature = "resman-worlds",
    all(feature = "server", feature = "resman-plugins")
))]
use super::super::text::clean;
#[cfg(any(
    feature = "resman-worlds",
    all(feature = "server", feature = "resman-plugins")
))]
use super::error;
#[cfg(feature = "resman-worlds")]
use super::size;

#[cfg(feature = "resman-screenshots")]
pub use crate::shared::content::delete;
#[cfg(feature = "resman-servers")]
pub use crate::shared::content::remove_server;
#[cfg(feature = "server")]
pub use crate::shared::content::{mod_rows, shown_name};
pub use crate::shared::content::{remove, rows, toggle};
#[cfg(feature = "resman-screenshots")]
pub use crate::shared::open;

#[cfg(all(feature = "server", feature = "resman-plugins"))]
pub(super) fn plugin_rows(dir: &Path) -> Outcome<Vec<ContentRow>> {
    use rmlib::extra::resman::plugins;
    let found = plugins::scan_dir(dir).map_err(error)?;
    Ok(found
        .into_iter()
        .map(|p| {
            let version = clean(p.version.as_deref().unwrap_or(""));
            ContentRow {
                file: shown_name(&p.path),
                name: clean(&p.name),
                version,
                about: clean(p.description.as_deref().unwrap_or("")),
                enabled: p.enabled,
                path: p.path,
                ..ContentRow::default()
            }
        })
        .collect())
}

#[cfg(feature = "resman-worlds")]
pub fn backup(dir: &Path, world: &str) -> Outcome<String> {
    use rmlib::extra::resman::worlds::{BackupOptions, Worlds};
    let made = Worlds::at(dir)
        .backup(world, &BackupOptions::default())
        .map_err(error)?;
    let skipped = match made.skipped.len() {
        0 => String::new(),
        n => format!("; {n} links or special files were left out"),
    };
    Ok(clean(&format!(
        "backed up {world} as {} ({}){skipped}",
        made.id,
        size(made.size)
    )))
}

#[cfg(feature = "resman-worlds")]
pub fn backups(dir: PathBuf, world: String) -> Outcome<(PathBuf, String, Vec<BackupRow>)> {
    use rmlib::extra::resman::worlds::Worlds;
    let rows = Worlds::at(&dir)
        .backups(&world)
        .map_err(error)?
        .into_iter()
        .map(|b| BackupRow {
            label: clean(&format!(
                "{}  {} UTC  {:>9}  {}",
                b.id,
                crate::shared::date_of(b.created),
                size(b.size),
                b.reason.as_str()
            )),
            id: b.id,
        })
        .collect();
    Ok((dir, world, rows))
}

#[cfg(feature = "resman-worlds")]
pub fn restore(dir: &Path, world: &str, backup: String) -> Outcome<String> {
    use rmlib::extra::resman::worlds::{RestoreOptions, Worlds};
    let mut options = RestoreOptions::default();
    options.backup = Some(backup);
    // It was asked for
    options.replace = true;
    let done = Worlds::at(dir).restore(world, &options).map_err(error)?;
    let before = done
        .replaced
        .map(|b| format!("; the world before is backup {}", b.id))
        .unwrap_or_default();
    Ok(clean(&format!(
        "restored {} from {}{before}",
        done.world, done.from.id
    )))
}
