//! Bundled languages of the window and their installation for `rml init`.

pub const DEFAULTS: &[(&str, &str)] = &[
    ("en.json", include_str!("../assets/langs/en.json")),
    ("uk.json", include_str!("../assets/langs/uk.json")),
    ("ru.json", include_str!("../assets/langs/ru.json")),
];

pub fn dir() -> std::path::PathBuf {
    musutils::fs::config::config_dir("rml").join("langs")
}

pub fn install(force: bool) -> std::io::Result<()> {
    let dir = dir();
    std::fs::create_dir_all(&dir)?;
    for (name, contents) in DEFAULTS {
        let path = dir.join(name);
        // A link is replaced, never written through
        if force || path.symlink_metadata().is_err() {
            musutils::fs::write_atomic(path, contents)?;
        }
    }
    Ok(())
}
