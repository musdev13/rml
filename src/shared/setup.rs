//! The directories of rml, and what `rml doctor` checks.

use std::path::{Path, PathBuf};

use rmlib::core::cancellation::CancellationToken;
use rmlib::core::config::{
    DEFAULT_PATHS_CONFIG, PATH_KEYS, Paths, configured_instances_path, configured_servers_path,
    path_overrides,
};
use rmlib::core::dir_size::{DataDir, DirSize, data_dirs, dir_size};
use rmlib::core::java::{JavaInstall, JavaKind, available_java};

use super::{Outcome, error};

/// One directory of `paths.json`.
#[derive(Clone, Debug)]
pub struct Directory {
    pub key: &'static str,
    /// As `paths.json` has it.
    pub configured: String,
    /// What is used: of the environment or the file, `~` expanded.
    pub path: PathBuf,
    pub default: String,
    /// An option or a variable stands over the file.
    pub overridden: bool,
    pub exists: bool,
    pub writable: bool,
}

/// The first directory that exists, from the path up, takes new files.
pub fn writable(path: &Path) -> bool {
    path.ancestors()
        .find(|dir| dir.exists())
        .is_some_and(|dir| dir.is_dir() && tempfile::tempfile_in(dir).is_ok())
}

/// The runtimes in the runtime directory whose `java` is there.
pub fn managed_java(runtime_path: &Path) -> Vec<JavaInstall> {
    let mut found = available_java(runtime_path);
    found.retain(|java| java.kind == JavaKind::Managed && java.executable.is_file());
    found
}

pub fn directories() -> Outcome<Vec<Directory>> {
    let stored = Paths::configured().map_err(error)?;
    let instances = configured_instances_path().map_err(error)?;
    let servers = configured_servers_path().map_err(error)?;
    let over = path_overrides();
    let one = |key: &'static str| {
        let (configured, given) = match key {
            "versions_path" => (&stored.versions, &over.versions),
            "assets_path" => (&stored.assets, &over.assets),
            "libs_path" => (&stored.libs, &over.libs),
            "auth_path" => (&stored.auth, &over.auth),
            "runtime_path" => (&stored.runtime, &over.runtime),
            "servers_path" => (&servers, &over.servers),
            _ => (&instances, &over.instances),
        };
        let path = given
            .clone()
            .unwrap_or_else(|| musutils::fs::expand(configured));
        Directory {
            key,
            configured: configured.clone(),
            default: DEFAULT_PATHS_CONFIG[key]
                .as_str()
                .unwrap_or_default()
                .to_string(),
            overridden: given.is_some(),
            exists: path.is_dir(),
            writable: writable(&path),
            path,
        }
    };
    Ok(PATH_KEYS.into_iter().map(one).collect())
}

/// The key of `paths.json` of a data directory.
pub fn size_key(kind: DataDir) -> Option<&'static str> {
    Some(match kind {
        DataDir::Versions => "versions_path",
        DataDir::Assets => "assets_path",
        DataDir::Libraries => "libs_path",
        DataDir::Runtimes => "runtime_path",
        DataDir::Instances => "instances_path",
        DataDir::Servers => "servers_path",
        _ => return None,
    })
}

/// Counts one data directory after the other and answers with each.
pub fn sizes(cancel: &CancellationToken, mut found: impl FnMut(Outcome<(&'static str, DirSize)>)) {
    let dirs = match data_dirs() {
        Ok(dirs) => dirs,
        Err(e) => return found(Err(error(e))),
    };
    for (kind, dir) in dirs {
        let Some(key) = size_key(kind) else {
            continue;
        };
        let Some(size) = dir_size(&dir, cancel) else {
            return;
        };
        found(Ok((key, size)));
    }
}

/// One line of the check.
#[derive(Clone, Debug)]
pub struct Check {
    pub ok: bool,
    pub text: String,
}

/// What `rml doctor` looks at, but for the network.
pub fn check() -> Outcome<Vec<Check>> {
    let paths = Paths::load().map_err(error)?;
    let mut checks: Vec<Check> = [
        paths.versions_pathbuf(),
        paths.assets_pathbuf(),
        paths.libs_pathbuf(),
        paths.auth_pathbuf(),
    ]
    .into_iter()
    .map(|path| {
        let ok = writable(&path);
        let path = super::text::sanitize(&path.display().to_string());
        let text = if ok {
            format!("Can write to {path}")
        } else {
            format!("Cannot write to {path}")
        };
        Check { ok, text }
    })
    .collect();
    let on_path = match std::process::Command::new("java").arg("-version").output() {
        Ok(out) if out.status.success() => {
            Some(String::from_utf8_lossy(&out.stderr).trim().to_string())
        }
        _ => None,
    };
    let managed = managed_java(&paths.runtime_pathbuf());
    // Either is enough to run the game
    let java = on_path.is_some() || !managed.is_empty();
    checks.push(Check {
        ok: java,
        text: match &on_path {
            Some(version) => {
                let first = version.lines().next().unwrap_or_default();
                format!("Java on PATH: {}", super::text::sanitize(first))
            }
            None => "Java unavailable on PATH".into(),
        },
    });
    checks.extend(managed.iter().map(|java| Check {
        ok: true,
        text: super::text::sanitize(&format!(
            "Java {} in the runtime directory ({})",
            java.version.trim(),
            java.name
        )),
    }));
    Ok(checks)
}

/// `rml init --force`: the default directories, sample themes and icons.
pub fn restore_defaults() -> Outcome<()> {
    rmlib::core::config::init(true).map_err(error)?;
    crate::themes::install(true).map_err(error)?;
    crate::icons::install(true).map_err(error)
}
