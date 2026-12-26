//! The fonts in the program. Their licence is in `assets/gui/fonts/LICENSES.txt`.

use std::sync::OnceLock;

use iced::advanced::graphics::text::cosmic_text::{
    self, Attrs, Buffer, FontSystem, Metrics, Shaping, fontdb,
};
use iced::advanced::graphics::text::font_system;
use iced::font::{Family, Weight};

use crate::gui::prefs;

macro_rules! files {
    ($($name:literal),+ $(,)?) => {
        pub const FILES: &[&[u8]] = &[
            $(include_bytes!(concat!("../../../assets/gui/fonts/", $name, ".ttf"))),+
        ];
    };
}

files!(
    "adwaita-sans-400",
    "adwaita-sans-500",
    "adwaita-sans-600",
    "manrope-400",
    "manrope-500",
    "manrope-600",
    "jetbrains-mono-400",
    "jetbrains-mono-500",
    "jetbrains-mono-600",
);

const INTER: &str = "Adwaita Sans";
const MONO: &str = "JetBrains Mono";

#[derive(Clone, Copy, Debug)]
pub struct Fonts {
    pub kind: prefs::Font,
    pub normal: iced::Font,
    pub medium: iced::Font,
    pub bold: iced::Font,
    pub mono: iced::Font,
}

impl Fonts {
    pub fn of(kind: prefs::Font) -> Self {
        let own = |family| (family, [Weight::Normal, Weight::Medium, Weight::Semibold]);
        let (family, [normal, medium, bold]) = match kind {
            prefs::Font::Inter => own(INTER),
            prefs::Font::Manrope => own("Manrope"),
            prefs::Font::Mono => own(MONO),
            prefs::Font::System => *system(),
        };
        let font = |weight| iced::Font {
            family: Family::Name(family),
            weight,
            ..iced::Font::DEFAULT
        };
        Self {
            kind,
            normal: font(normal),
            medium: font(medium),
            bold: font(bold),
            mono: iced::Font::with_name(MONO),
        }
    }
}

/// A family of the system and the weights it has. What is not there must not be
/// asked for: the text is then drawn with any font that has the weight, which on
/// Windows was one of signs only.
fn system() -> &'static (&'static str, [Weight; 3]) {
    static SYSTEM: OnceLock<(&str, [Weight; 3])> = OnceLock::new();
    SYSTEM.get_or_init(|| {
        let mut wanted: Vec<String> = named_by_fontconfig().into_iter().collect();
        let mut fonts = font_system().write().expect("the fonts are not poisoned");
        let fonts = fonts.raw();
        wanted.extend(
            [
                "Segoe UI",
                fonts.db().family_name(&fontdb::Family::SansSerif),
                "Noto Sans",
                "DejaVu Sans",
                "Liberation Sans",
                "Helvetica Neue",
                "Arial",
            ]
            .map(String::from),
        );
        let found = wanted
            .into_iter()
            .find_map(|name| Some((weights(fonts, &name)?, name)));
        match found {
            Some((weights, name)) => (name.leak(), weights),
            None => (INTER, [Weight::Normal, Weight::Medium, Weight::Semibold]),
        }
    })
}

/// What the desktop calls its font, which is not always one that is installed.
fn named_by_fontconfig() -> Option<String> {
    if cfg!(windows) {
        return None;
    }
    let mut command = std::process::Command::new("fc-match");
    let output = command
        .args(["-f", "%{family[0]}", "sans-serif"])
        .output()
        .ok()?;
    let name = String::from_utf8(output.stdout).ok()?;
    (output.status.success() && !name.is_empty()).then_some(name)
}

/// The weights of a family for normal, medium and bold text. `None` if it is not
/// there, or lacks letters that the program shows.
fn weights(fonts: &mut FontSystem, family: &str) -> Option<[Weight; 3]> {
    let faces = fonts.db().faces().filter(|face| {
        face.style == fontdb::Style::Normal
            && face.stretch == fontdb::Stretch::Normal
            && face.families.iter().any(|(name, _)| name == family)
    });
    let there: Vec<u16> = faces.map(|face| face.weight.0).collect();
    if !there.contains(&400) || !draws(fonts, family, 400) {
        return None;
    }
    let first = |among: &[(u16, Weight)]| {
        let found = among.iter().find(|(w, _)| there.contains(w));
        found.map_or(Weight::Normal, |(_, weight)| *weight)
    };
    let (semibold, bold) = ((600, Weight::Semibold), (700, Weight::Bold));
    Some([
        Weight::Normal,
        first(&[(500, Weight::Medium), semibold]),
        first(&[semibold, bold, (500, Weight::Medium)]),
    ])
}

/// Whether the family itself has the letters, Cyrillic ones too.
fn draws(fonts: &mut FontSystem, family: &str, weight: u16) -> bool {
    let attrs = Attrs::new()
        .family(cosmic_text::Family::Name(family))
        .weight(cosmic_text::Weight(weight));
    let mut buffer = Buffer::new(fonts, Metrics::new(14.0, 20.0));
    let text = "Appearance 09 \u{416}\u{457}";
    buffer.set_text(fonts, text, &attrs, Shaping::Advanced, None);
    buffer.shape_until_scroll(fonts, false);
    let mut glyphs = buffer.layout_runs().flat_map(|run| run.glyphs.iter());
    glyphs.all(|glyph| {
        let face = fonts.db().face(glyph.font_id);
        let same = face.is_some_and(|f| f.families.iter().any(|(name, _)| name == family));
        same && glyph.glyph_id != 0
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every weight is drawn with the family itself, whatever is installed here.
    #[test]
    fn the_system_font_has_every_weight_it_is_asked_for() {
        crate::gui::tests::load_fonts();
        let fonts = Fonts::of(prefs::Font::System);
        let Family::Name(family) = fonts.normal.family else {
            panic!("{:?}", fonts.normal);
        };
        println!("{fonts:?}");
        let mut system = font_system().write().unwrap();
        let system = system.raw();
        for font in [fonts.normal, fonts.medium, fonts.bold] {
            let weight = match font.weight {
                Weight::Normal => 400,
                Weight::Medium => 500,
                Weight::Semibold => 600,
                _ => 700,
            };
            assert!(draws(system, family, weight), "{family} {weight}");
        }
    }

    #[test]
    fn a_font_that_is_not_there_is_not_taken() {
        let mut system = font_system().write().unwrap();
        assert!(weights(system.raw(), "No such font").is_none());
    }
}
