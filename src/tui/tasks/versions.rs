//! Minecraft versions, mod loaders and Java on this computer and elsewhere.

use std::path::Path;

use rmlib::core::config::Paths;
use rmlib::core::java::{JavaKind, available_java, java_major};
use rmlib::core::version::{VersionError, remove_version};

use super::super::app::{JavaRow, Outcome};
use super::super::text::clean;
use super::error;
pub use crate::shared::versions::{game_versions, loader_versions};

pub fn java() -> Outcome<Vec<JavaRow>> {
    let dir = Paths::load().map_err(error)?.runtime_pathbuf();
    Ok(available_java(&dir)
        .into_iter()
        .map(|java| JavaRow {
            name: java.name,
            version: clean(&java.version),
            managed: java.kind == JavaKind::Managed,
            path: clean(&java.executable.display().to_string()),
        })
        .collect())
}

/// Removes a version and the loaders installed for it. Libraries and assets are
/// shared: `rml clean` removes what nothing needs.
pub fn remove(id: &str) -> Outcome<String> {
    let versions = Paths::load().map_err(error)?.versions_pathbuf();
    remove_in(&versions, id)
}

pub fn remove_in(versions: &Path, id: &str) -> Outcome<String> {
    remove_version(versions, id).map_err(|e| match e {
        VersionError::NotFound(_) => format!("{} is not installed", clean(id)),
        e => error(e),
    })?;
    Ok(format!("removed {id}; `rml clean` frees its libraries"))
}

/// The Java major version this version runs on.
pub async fn java_needed(id: &str) -> Outcome<u32> {
    let dir = Paths::load().map_err(error)?.versions_pathbuf();
    java_major(&dir, id).await.map_err(error)
}
