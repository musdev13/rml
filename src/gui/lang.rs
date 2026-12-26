//! The languages of the window: a JSON file each, with the same keys, which
//! [`super::strings`] gives names.
//!
//! `rml init` puts those of the program (`assets/langs/`) into `langs/` of the
//! configuration directory. The files there are the languages there are; without
//! any, those of the program are used. A text that a file lacks, for example
//! because it is from an older version, is taken from the program.
//!
//! A text may have places to fill, as in `{count} mods`. One that depends on a
//! number has a form for each case of the language instead: `one`, `few`, `many`
//! and `other`, chosen by [`count`].

use std::collections::{BTreeSet, HashMap};
use std::fmt::Display;
use std::path::Path;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::Value;

use super::prefs::SYSTEM;
use crate::langs::DEFAULTS;
use crate::shared::text::{clean, sanitize};

/// The largest file read.
const LIMIT: u64 = 4 * 1024 * 1024;

/// Keys are `part.name`.
type Table = HashMap<String, Value>;

struct Language {
    /// The name of its file, without the ending.
    id: String,
    texts: Table,
}

struct Languages {
    /// At least one. Each has every text.
    list: Vec<Language>,
    /// Files that are no language.
    problems: Vec<String>,
}

static LANGUAGES: OnceLock<Languages> = OnceLock::new();
static CURRENT: AtomicUsize = AtomicUsize::new(0);

fn languages() -> &'static Languages {
    LANGUAGES.get_or_init(|| Languages {
        list: bundled(),
        problems: Vec::new(),
    })
}

fn parse(text: &str) -> Option<Table> {
    let parts: HashMap<String, HashMap<String, Value>> = serde_json::from_str(text).ok()?;
    let parts = parts.into_iter().flat_map(|(part, texts)| {
        let key = move |(name, text)| (format!("{part}.{name}"), text);
        texts.into_iter().map(key)
    });
    Some(parts.collect())
}

fn bundled() -> Vec<Language> {
    let read = |(file, text): &(&str, &str)| Language {
        id: file.trim_end_matches(".json").into(),
        texts: parse(text).unwrap_or_else(|| panic!("{file} is not a language")),
    };
    DEFAULTS.iter().map(read).collect()
}

/// Reads the languages of `dir`. Only the first call has an effect.
pub fn load(dir: &Path) {
    let _ = LANGUAGES.set(read(dir));
}

fn read(dir: &Path) -> Languages {
    let own = bundled();
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|e| e == "json"))
        .collect();
    files.sort();
    let (mut list, mut problems) = (Vec::new(), Vec::new());
    for path in files {
        let small = std::fs::metadata(&path).is_ok_and(|m| m.is_file() && m.len() <= LIMIT);
        let text = small.then(|| std::fs::read_to_string(&path).ok()).flatten();
        let Some(texts) = text.as_deref().and_then(parse) else {
            problems.push(clean(&path.display().to_string()));
            continue;
        };
        let id = path.file_stem().unwrap_or_default().to_string_lossy();
        list.push(whole(id.into_owned(), texts, &own));
    }
    if list.is_empty() {
        list = own;
    }
    Languages { list, problems }
}

/// Fills in what `texts` lacks or has in a form that cannot be used.
fn whole(id: String, mut texts: Table, own: &[Language]) -> Language {
    let name = texts.remove("language.name");
    let name = name.and_then(|n| n.as_str().map(sanitize));
    let english = &own[0].texts;
    let same = own.iter().find(|l| l.id.eq_ignore_ascii_case(&id));
    let base = same.map_or(english, |l| &l.texts);
    let mut all: Table = base
        .iter()
        .map(|(key, value)| {
            let found = texts.remove(key).filter(|t| fits(t, value));
            (key.clone(), found.unwrap_or_else(|| value.clone()))
        })
        .collect();
    let name = name.filter(|n| !n.trim().is_empty());
    let known = same.and_then(|l| l.texts["language.name"].as_str());
    let name = name.unwrap_or_else(|| known.unwrap_or(&id).to_string());
    all.insert("language.name".into(), name.into());
    Language { id, texts: all }
}

/// Whether a text can stand for the one of the program: it has forms if that has,
/// and no places which are not filled.
fn fits(text: &Value, own: &Value) -> bool {
    let places = |value: &Value| -> Option<BTreeSet<String>> {
        let texts: Option<Vec<&str>> = match value {
            Value::Object(forms) => forms.values().map(Value::as_str).collect(),
            other => other.as_str().map(|text| vec![text]),
        };
        Some(texts?.into_iter().flat_map(places).collect())
    };
    let (Some(have), Some(mut known)) = (places(text), places(own)) else {
        return false;
    };
    if own.is_object() {
        known.insert("count".into());
    }
    let empty = text.as_object().is_some_and(serde_json::Map::is_empty);
    text.is_object() == own.is_object() && !empty && have.is_subset(&known)
}

/// The names in curly braces.
fn places(text: &str) -> Vec<String> {
    let parts = text.split('{').skip(1);
    parts
        .filter_map(|p| Some(p.split_once('}')?.0.to_string()))
        .collect()
}

/// Files of `langs/` that could not be read.
pub fn problems() -> &'static [String] {
    &languages().problems
}

/// The id of each language and what those who speak it call it.
pub fn list() -> Vec<(String, String)> {
    let name = |l: &Language| {
        l.texts["language.name"]
            .as_str()
            .unwrap_or(&l.id)
            .to_string()
    };
    let all: Vec<_> = languages()
        .list
        .iter()
        .map(|l| (l.id.clone(), name(l)))
        .collect();
    let twice = |name: &str| all.iter().filter(|(_, n)| n == name).count() > 1;
    all.iter()
        .map(|(id, name)| match twice(name) {
            true => (id.clone(), format!("{name} ({})", sanitize(id))),
            false => (id.clone(), name.clone()),
        })
        .collect()
}

/// Changes the language of everything that is drawn from now on.
pub fn set(language: &str) {
    // Tests run side by side in one process and compare with English
    if cfg!(test) && std::env::var_os("RML_GUI_LANG").is_none() {
        return;
    }
    let wanted = match language {
        SYSTEM => of_the_system(),
        other => other.to_string(),
    };
    let ids: Vec<&str> = languages().list.iter().map(|l| l.id.as_str()).collect();
    CURRENT.store(choose(&wanted, &ids), Ordering::Relaxed);
}

/// `uk-UA` is that file, or else `uk`, or else English, or else the first.
fn choose(wanted: &str, ids: &[&str]) -> usize {
    let plain = |id: &str| id.replace('_', "-").to_lowercase();
    let wanted = plain(wanted.split(['.', '@']).next().unwrap_or_default());
    let short = wanted.split('-').next().unwrap_or_default();
    [&*wanted, short, "en"]
        .iter()
        .find_map(|want| ids.iter().position(|id| plain(id) == **want))
        .unwrap_or(0)
}

fn of_the_system() -> String {
    let chosen = cfg!(test).then(|| std::env::var("RML_GUI_LANG").ok());
    let chosen = chosen.flatten().or_else(sys_locale::get_locale);
    chosen.unwrap_or_default()
}

fn find(key: &str) -> (&'static Value, &'static str) {
    let all = &languages().list;
    let language = &all[CURRENT.load(Ordering::Relaxed).min(all.len() - 1)];
    match language.texts.get(key) {
        Some(value) => (value, &language.id),
        None => panic!("no text {key}"),
    }
}

/// A text without places to fill.
pub fn text(key: &str) -> &'static str {
    find(key).0.as_str().unwrap_or_default()
}

/// A text with its places filled.
pub fn fill(key: &str, with: &[(&str, &dyn Display)]) -> String {
    put(text(key), with)
}

/// A text in the form for the number `n`, which also fills `{count}`.
pub fn count(key: &str, n: u64, with: &[(&str, &dyn Display)]) -> String {
    let (forms, language) = find(key);
    let form = forms.get(form(language, n));
    let form = form.or_else(|| forms.get("other")).unwrap_or(forms);
    let mut all: Vec<(&str, &dyn Display)> = vec![("count", &n)];
    all.extend(with);
    put(form.as_str().unwrap_or_default(), &all)
}

/// The case of a number, as in the rules of CLDR for whole numbers. A language that
/// is not listed has `one` for 1 and `other`.
fn form(language: &str, n: u64) -> &'static str {
    let short = language.split(['-', '_']).next().unwrap_or_default();
    match (short.to_lowercase().as_str(), n % 10, n % 100) {
        ("uk" | "ru" | "be", 1, tens) if tens != 11 => "one",
        ("pl", ..) if n == 1 => "one",
        ("uk" | "ru" | "be" | "pl", 2..=4, tens) if !(12..=14).contains(&tens) => "few",
        ("uk" | "ru" | "be" | "pl", ..) => "many",
        _ if n == 1 => "one",
        _ => "other",
    }
}

/// Fills each place once: what is put in is not looked at again.
fn put(text: &str, with: &[(&str, &dyn Display)]) -> String {
    let mut out = String::with_capacity(text.len() + 16);
    let mut rest = text;
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        rest = &rest[start..];
        let place = rest.find('}').and_then(|end| {
            let found = with.iter().find(|(name, _)| *name == &rest[1..end])?;
            Some((end, found.1))
        });
        match place {
            Some((end, value)) => {
                out.push_str(&value.to_string());
                rest = &rest[end + 1..];
            }
            None => {
                out.push('{');
                rest = &rest[1..];
            }
        }
    }
    out + rest
}

#[cfg(test)]
mod tests {
    use super::*;

    fn places(text: &str) -> BTreeSet<String> {
        super::places(text).into_iter().collect()
    }

    /// The forms of a text, a plain one being the only form.
    fn forms(value: &Value) -> Vec<(&str, &str)> {
        match value {
            Value::Object(forms) => {
                let forms = forms.iter();
                forms
                    .map(|(k, v)| (k.as_str(), v.as_str().expect("a text")))
                    .collect()
            }
            _ => vec![("", value.as_str().expect("a text"))],
        }
    }

    #[test]
    fn every_language_has_the_same_texts_with_the_same_places() {
        let all = bundled();
        let english = &all[0].texts;
        for Language { id, texts: table } in &all {
            let keys = |t: &Table| t.keys().cloned().collect::<BTreeSet<_>>();
            let (have, want) = (keys(table), keys(english));
            let missing: Vec<_> = want.symmetric_difference(&have).collect();
            assert!(missing.is_empty(), "{id}: {missing:?}");
            for (key, value) in table {
                let wanted = &english[key];
                assert_eq!(value.is_object(), wanted.is_object(), "{id}: {key}");
                let cases: BTreeSet<&str> = forms(value).iter().map(|f| f.0).collect();
                if value.is_object() {
                    let all: &[&str] = match id.as_str() {
                        "en" => &["one", "other"],
                        _ => &["one", "few", "many"],
                    };
                    assert_eq!(cases, all.iter().copied().collect(), "{id}: {key}");
                }
                let all: BTreeSet<String> =
                    forms(wanted).iter().flat_map(|f| places(f.1)).collect();
                for (case, text) in forms(value) {
                    assert!(!text.trim().is_empty(), "{id}: {key}");
                    // `1 mod` may be `a mod`
                    let mut have = places(text);
                    if value.is_object() {
                        have.insert("count".into());
                    }
                    let mut all = all.clone();
                    if value.is_object() {
                        all.insert("count".into());
                    }
                    assert_eq!(have, all, "{id}: {key} {case}");
                }
            }
        }
    }

    #[test]
    fn numbers_have_their_case() {
        let of = |n| form("ru", n);
        assert_eq!([1, 21, 101].map(of), ["one"; 3]);
        assert_eq!([2, 3, 4, 22, 104].map(of), ["few"; 5]);
        assert_eq!([0, 5, 11, 12, 14, 111, 112].map(of), ["many"; 7]);
        assert_eq!(
            [0, 1, 2, 21].map(|n| form("en", n)),
            ["other", "one", "other", "other"]
        );
    }

    #[test]
    fn what_is_put_in_is_not_filled_again() {
        let with: [(&str, &dyn Display); 2] = [("a", &"{b}"), ("b", &2)];
        assert_eq!(put("{a} {b} {c} {", &with), "{b} 2 {c} {");
    }

    #[test]
    fn the_files_of_the_user_are_the_languages() {
        let dir = tempfile::tempdir().unwrap();
        let none = read(&dir.path().join("none"));
        assert_eq!(none.list.len(), DEFAULTS.len());
        let put = |name: &str, text: &str| std::fs::write(dir.path().join(name), text).unwrap();
        put(
            "de.json",
            r#"{"language":{"name":"Deutsch"},"common":{"back":"Zurück"}}"#,
        );
        put(
            "uk.json",
            r#"{"common":{"back":"Взад","stop":7,"stop_what":"{gone}"}}"#,
        );
        put("notes.txt", "{}");
        put("broken.json", "{");
        let found = read(dir.path());
        assert_eq!(found.problems.len(), 1);
        let ids: Vec<_> = found.list.iter().map(|l| l.id.as_str()).collect();
        assert_eq!(ids, ["de", "uk"]);
        let text = |at: usize, key: &str| found.list[at].texts[key].as_str().unwrap();
        assert_eq!(text(0, "language.name"), "Deutsch");
        assert_eq!(text(0, "common.back"), "Zurück");
        assert_eq!(text(0, "common.cancel"), "Cancel");
        // What is missing or cannot be used is that of the program
        let own = &bundled()[1].texts;
        assert_eq!(text(1, "common.back"), "Взад");
        for key in [
            "common.cancel",
            "common.stop",
            "common.stop_what",
            "language.name",
        ] {
            assert_eq!(text(1, key), own[key].as_str().unwrap(), "{key}");
        }
    }

    #[test]
    fn the_closest_language_is_chosen() {
        let ids = ["de", "en", "pt-BR", "uk"];
        let of = |wanted| choose(wanted, &ids);
        assert_eq!(["uk_UA.UTF-8", "uk-UA", "uk"].map(of), [3; 3]);
        assert_eq!(["pt-br", "de-AT", "fr", ""].map(of), [2, 0, 1, 1]);
        assert_eq!(choose("fr", &["de"]), 0);
    }
}
