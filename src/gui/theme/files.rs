//! The themes there are: those in the program and those of the user.

use std::path::{Path, PathBuf};

use serde_json::Value;

use super::derive::Theme;
use crate::gui::strings::appearance as words;
use crate::shared::text::clean;
use crate::shared::{Outcome, error};

/// The theme of the design; the terminal interface has no use for it.
const OWN: (&str, &str) = ("rml.json", include_str!("../../../assets/gui/rml.json"));

/// The largest theme file read.
const LIMIT: u64 = 1024 * 1024;

#[derive(Clone, Debug)]
pub struct Themes {
    list: Vec<Theme>,
    /// The content and file of each, in the order of `list`.
    sources: Vec<(Value, Option<PathBuf>)>,
    /// What is wrong with files of the user.
    pub problems: Vec<String>,
}

impl Themes {
    pub fn bundled() -> Self {
        let mut themes = Self {
            list: Vec::new(),
            sources: Vec::new(),
            problems: Vec::new(),
        };
        for (file, text) in std::iter::once(&OWN).chain(crate::themes::DEFAULTS) {
            let value: Option<Value> = serde_json::from_str(text).ok();
            if let Some(value) = value
                && let Some(theme) = Theme::parse(&value, file)
            {
                themes.list.push(theme);
                themes.sources.push((value, None));
            }
        }
        themes
    }

    /// Those of the program and of `dir`; a file there replaces a theme of its name.
    pub fn load(dir: &Path) -> Self {
        let mut themes = Self::bundled();
        let mut files: Vec<_> = std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.extension().is_some_and(|e| e == "json"))
            .collect();
        files.sort();
        for path in files {
            let stem = path.file_stem().unwrap_or_default().to_string_lossy();
            let found = read(&path).and_then(|v| Some((Theme::parse(&v, &stem)?, v)));
            match found {
                Some((theme, value)) => {
                    let same = |t: &Theme| t.name.eq_ignore_ascii_case(&theme.name);
                    if let Some(at) = themes.list.iter().position(same) {
                        themes.list.remove(at);
                        themes.sources.remove(at);
                    }
                    themes.list.push(theme);
                    themes.sources.push((value, Some(path)));
                }
                None => themes.problems.push(clean(&path.display().to_string())),
            }
        }
        themes
    }

    /// Each with its content and, for one of the user, its file.
    pub fn entries(&self) -> impl Iterator<Item = (&Theme, &Value, Option<&Path>)> {
        let sources = self.sources.iter();
        self.list
            .iter()
            .zip(sources)
            .map(|(theme, (value, path))| (theme, value, path.as_deref()))
    }

    /// The theme called `name`, or the first.
    pub fn named(&self, name: &str) -> &Theme {
        let same = |t: &&Theme| t.name.eq_ignore_ascii_case(name);
        self.list.iter().find(same).unwrap_or(&self.list[0])
    }

    pub fn names(&self) -> Vec<String> {
        self.list.iter().map(|t| t.name.clone()).collect()
    }

    #[cfg(test)]
    pub fn all(&self) -> &[Theme] {
        &self.list
    }
}

fn read(path: &Path) -> Option<Value> {
    let data = std::fs::metadata(path).ok()?;
    if !data.is_file() || data.len() > LIMIT {
        return None;
    }
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}

/// The file a new theme of this name gets.
fn file_for(dir: &Path, name: &str) -> PathBuf {
    let slug: String = name
        .to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect();
    let slug = slug.trim_matches('-');
    let slug = if slug.is_empty() { "theme" } else { slug };
    dir.join(format!("{slug}.json"))
}

fn text(value: &Value) -> Outcome<Vec<u8>> {
    let mut text = serde_json::to_vec_pretty(value).map_err(error)?;
    text.push(b'\n');
    Ok(text)
}

/// Writes a file that is not there yet.
fn write_new(path: &Path, value: &Value) -> Outcome<()> {
    use std::io::Write;
    let file = std::fs::File::options()
        .write(true)
        .create_new(true)
        .open(path);
    let shown = clean(&path.display().to_string());
    let mut file = file.map_err(|e| words::not_written(&shown, &error(e)))?;
    file.write_all(&text(value)?).map_err(error)
}

/// A theme file of the user that is replaced or removed still has to be one.
fn theme_at(path: &Path) -> Outcome<Value> {
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    read(path)
        .filter(|value| Theme::parse(value, &stem).is_some())
        .ok_or_else(|| words::broken(&clean(&path.display().to_string())))
}

fn free_name(dir: &Path, name: &str, but: Option<&Path>) -> Outcome<String> {
    let name = name.trim();
    if name.is_empty() {
        return Err(words::no_name().into());
    }
    let themes = Themes::load(dir);
    let taken = themes.entries().any(|(theme, _, path)| {
        theme.name.eq_ignore_ascii_case(name) && (but.is_none() || path != but)
    });
    if taken {
        return Err(words::taken(&clean(name)));
    }
    Ok(name.to_string())
}

/// A new file in `dir`; nothing that is there is replaced.
pub fn create(dir: &Path, name: &str, mut value: Value) -> Outcome<String> {
    let name = free_name(dir, name, None)?;
    value["name"] = Value::String(name.clone());
    std::fs::create_dir_all(dir).map_err(error)?;
    write_new(&file_for(dir, &name), &value)?;
    Ok(name)
}

/// Replaces the content of a theme of the user and gives it this name; the file
/// stays. A file that is not a theme any more is left alone.
pub fn save(dir: &Path, path: &Path, name: &str, mut value: Value) -> Outcome<String> {
    theme_at(path)?;
    let name = free_name(dir, name, Some(path))?;
    value["name"] = Value::String(name.clone());
    musutils::fs::write_atomic(path, text(&value)?).map_err(error)?;
    Ok(name)
}

pub fn delete(path: &Path) -> Outcome<()> {
    theme_at(path)?;
    std::fs::remove_file(path).map_err(error)
}

/// Takes the theme of the file `source` into `dir`.
pub fn import(dir: &Path, source: &Path) -> Outcome<String> {
    let value = theme_at(source)?;
    let stem = source.file_stem().unwrap_or_default().to_string_lossy();
    let theme = Theme::parse(&value, &stem);
    let name = theme.map_or_else(|| stem.to_string(), |t| t.name);
    create(dir, &name, value)
}

/// Writes a theme to a file that is not there yet.
pub fn export(value: &Value, target: &Path) -> Outcome<()> {
    write_new(target, value)
}
