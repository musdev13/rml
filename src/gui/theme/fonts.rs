//! The fonts in the program. Their licence is in `assets/gui/fonts/LICENSES.txt`.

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
        let family = match kind {
            prefs::Font::Inter => Family::Name("Adwaita Sans"),
            prefs::Font::Manrope => Family::Name("Manrope"),
            prefs::Font::Mono => Family::Name(MONO),
            prefs::Font::System if cfg!(windows) => Family::Name("Segoe UI"),
            prefs::Font::System => Family::SansSerif,
        };
        // A weight the family does not have is taken from any font that has it: on
        // Windows that was Marlett for medium, which draws signs instead of letters.
        // Those in the program have all three, others are sure to have few
        let (medium, bold) = match kind {
            prefs::Font::System if cfg!(windows) => (Weight::Semibold, Weight::Semibold),
            prefs::Font::System => (Weight::Normal, Weight::Bold),
            _ => (Weight::Medium, Weight::Semibold),
        };
        let font = |weight| iced::Font {
            family,
            weight,
            ..iced::Font::DEFAULT
        };
        Self {
            kind,
            normal: font(Weight::Normal),
            medium: font(medium),
            bold: font(bold),
            mono: iced::Font::with_name(MONO),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_system_font_is_not_asked_for_a_medium_weight() {
        let fonts = Fonts::of(prefs::Font::System);
        for font in [fonts.normal, fonts.medium, fonts.bold] {
            assert_ne!(font.weight, Weight::Medium);
        }
    }
}
