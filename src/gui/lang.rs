//! The languages of the window. Their texts are in `assets/langs/`, one file each,
//! with the same keys; [`super::strings`] gives them names.
//!
//! A text may have places to fill, as in `{count} mods`. One that depends on a
//! number has a form for each case of the language instead: `one`, `few`, `many`
//! and `other`, chosen by [`count`].

use std::collections::HashMap;
use std::fmt::Display;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::Value;

use super::prefs::Language;

/// The id of each language and its file. English has every text.
const FILES: [(&str, &str); 3] = [
    ("en", include_str!("../../assets/langs/en.json")),
    ("uk", include_str!("../../assets/langs/uk.json")),
    ("ru", include_str!("../../assets/langs/ru.json")),
];

type Table = HashMap<String, Value>;

/// Keys are `part.name`.
static TABLES: LazyLock<[Table; 3]> = LazyLock::new(|| {
    FILES.map(|(id, file)| {
        let parts: HashMap<String, HashMap<String, Value>> =
            serde_json::from_str(file).unwrap_or_else(|e| panic!("{id}.json: {e}"));
        let parts = parts.into_iter();
        parts
            .flat_map(|(part, texts)| {
                let key = move |(name, text)| (format!("{part}.{name}"), text);
                texts.into_iter().map(key)
            })
            .collect()
    })
});

static CURRENT: AtomicUsize = AtomicUsize::new(0);

/// Changes the language of everything that is drawn from now on.
pub fn set(language: Language) {
    // Tests run side by side in one process and compare with English
    if cfg!(test) && std::env::var_os("RML_GUI_LANG").is_none() {
        return;
    }
    let id = match language {
        Language::System => of_the_system(),
        other => other.id().to_string(),
    };
    let known = |(name, _): &(&str, &str)| id.to_lowercase().starts_with(name);
    let at = FILES.iter().position(known).unwrap_or(0);
    CURRENT.store(at, Ordering::Relaxed);
}

fn of_the_system() -> String {
    let chosen = cfg!(test).then(|| std::env::var("RML_GUI_LANG").ok());
    let chosen = chosen.flatten().or_else(sys_locale::get_locale);
    chosen.unwrap_or_default()
}

fn find(key: &str) -> (&'static Value, usize) {
    let at = CURRENT.load(Ordering::Relaxed);
    match TABLES[at].get(key) {
        Some(value) => (value, at),
        None => match TABLES[0].get(key) {
            Some(value) => (value, 0),
            None => panic!("no text {key}"),
        },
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
    let (forms, at) = find(key);
    let form = forms.get(form(FILES[at].0, n));
    let form = form.or_else(|| forms.get("other")).unwrap_or(forms);
    let mut all: Vec<(&str, &dyn Display)> = vec![("count", &n)];
    all.extend(with);
    put(form.as_str().unwrap_or_default(), &all)
}

/// The case of a number, as in the rules of CLDR for whole numbers.
fn form(language: &str, n: u64) -> &'static str {
    match (language, n % 10, n % 100) {
        ("en", ..) => ["other", "one"][usize::from(n == 1)],
        (_, 1, tens) if tens != 11 => "one",
        (_, 2..=4, tens) if !(12..=14).contains(&tens) => "few",
        _ => "many",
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
    use std::collections::BTreeSet;

    use super::*;

    fn places(text: &str) -> BTreeSet<&str> {
        let parts = text.split('{').skip(1);
        parts.filter_map(|p| Some(p.split_once('}')?.0)).collect()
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
        let english = &TABLES[0];
        for (at, (id, _)) in FILES.iter().enumerate() {
            let table = &TABLES[at];
            let keys = |t: &Table| t.keys().cloned().collect::<BTreeSet<_>>();
            let (have, want) = (keys(table), keys(english));
            let missing: Vec<_> = want.symmetric_difference(&have).collect();
            assert!(missing.is_empty(), "{id}: {missing:?}");
            for (key, value) in table {
                let wanted = &english[key];
                assert_eq!(value.is_object(), wanted.is_object(), "{id}: {key}");
                let cases: BTreeSet<&str> = forms(value).iter().map(|f| f.0).collect();
                if value.is_object() {
                    let all: &[&str] = match *id {
                        "en" => &["one", "other"],
                        _ => &["one", "few", "many"],
                    };
                    assert_eq!(cases, all.iter().copied().collect(), "{id}: {key}");
                }
                let all: BTreeSet<&str> = forms(wanted).iter().flat_map(|f| places(f.1)).collect();
                for (case, text) in forms(value) {
                    assert!(!text.trim().is_empty(), "{id}: {key}");
                    // `1 mod` may be `a mod`
                    let mut have = places(text);
                    if value.is_object() {
                        have.insert("count");
                    }
                    let mut all = all.clone();
                    if value.is_object() {
                        all.insert("count");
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
}
