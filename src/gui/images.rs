//! Pictures: read and decoded in the background, then kept for drawing.

use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

use iced::Task;
use iced::widget::image::Handle;

use crate::gui::skin3d::{self, Quality, View};
use crate::shared::images::{Raw, Source, decode};

/// Pictures kept at once.
const KEPT: usize = 512;
/// The longest side kept, in pixels.
const SIDE: u32 = 256;
/// The same of a [`Source::Banner`].
const WIDE_SIDE: u32 = 1600;
/// Up to this side a picture is pixel art.
const PIXELS: u32 = 64;
const CARD: (u32, u32) = (200, 320);

#[derive(Clone, Debug)]
pub struct Picture {
    pub handle: Handle,
    /// Its pixels stay squares when it is enlarged.
    pub pixels: bool,
}

impl Picture {
    fn new(picture: image::DynamicImage) -> Self {
        Self::within(picture, SIDE)
    }

    fn within(picture: image::DynamicImage, most: u32) -> Self {
        let side = picture.width().max(picture.height());
        let picture = if side > most {
            picture.thumbnail(most, most)
        } else {
            picture
        };
        let picture = picture.into_rgba8();
        Self {
            pixels: side <= PIXELS,
            handle: Handle::from_rgba(picture.width(), picture.height(), picture.into_raw()),
        }
    }
}

/// The player of a card: at a fixed angle, at twice the size it is mostly shown.
fn card(skin: &image::RgbaImage, slim: bool, outer: bool) -> Option<Picture> {
    let (width, height) = CARD;
    let picture = {
        let (view, quality) = (View::THREE_QUARTER, Quality::Smooth);
        skin3d::render(skin, slim, outer, view, width, height, quality)?
    };
    Some(Picture {
        pixels: false,
        handle: Handle::from_rgba(width, height, picture.into_raw()),
    })
}

/// The block pictures in the program: `grass`, `chest`, `sword`, `server`, `unknown`.
pub fn block(name: &str) -> &'static Picture {
    static BLOCKS: OnceLock<HashMap<&str, Picture>> = OnceLock::new();
    let blocks = BLOCKS.get_or_init(|| {
        let read = |(file, bytes): &(&'static str, &[u8])| {
            let name = file.trim_end_matches(".png");
            Some((name, Picture::new(decode(bytes)?)))
        };
        crate::icons::DEFAULTS.iter().filter_map(read).collect()
    });
    blocks.get(name).unwrap_or_else(|| &blocks["unknown"])
}

#[derive(Default)]
pub struct Images {
    /// `None` while it is loaded, and if it cannot be shown.
    pictures: HashMap<Source, Option<Picture>>,
    raw: Arc<Raw>,
}

/// A picture that was asked for.
pub type Loaded = (Source, Option<Picture>);

impl Images {
    pub fn get(&self, source: &Source) -> Option<&Picture> {
        self.pictures.get(source)?.as_ref()
    }

    /// Loads it, unless that was done before.
    pub fn load(&mut self, source: Source) -> Task<Loaded> {
        if self.pictures.contains_key(&source) {
            return Task::none();
        }
        if self.pictures.len() >= KEPT {
            self.pictures.clear();
        }
        self.pictures.insert(source.clone(), None);
        let raw = Arc::clone(&self.raw);
        Task::future(async move {
            let most = match source {
                Source::Banner(_) => WIDE_SIDE,
                _ => SIDE,
            };
            let model = match source {
                Source::Model { slim, outer, .. } => Some((slim, outer)),
                _ => None,
            };
            // The model is drawn here too, off the thread of the window
            let made = move |p: image::DynamicImage| match model {
                Some((slim, outer)) => card(&p.into_rgba8(), slim, outer),
                None => Some(Picture::within(p, most)),
            };
            let picture = raw.load(source.clone(), false, made);
            let picture = picture.await;
            (source, picture)
        })
    }

    pub fn accept(&mut self, (source, picture): Loaded) {
        self.pictures.insert(source, picture);
    }

    /// In tests, where nothing is downloaded: the picture of a skin made of this texture.
    #[cfg(test)]
    pub fn put(&mut self, source: Source, skin: &image::RgbaImage) {
        let picture = match source {
            Source::Model { slim, outer, .. } => card(skin, slim, outer),
            _ => Some(Picture::new(skin.clone().into())),
        };
        self.pictures.insert(source, picture);
    }

    /// Reads the files again when they are next asked for: they may have changed.
    pub fn forget_files(&mut self) {
        let is_file = |s: &Source| {
            matches!(
                s,
                Source::File(_) | Source::Screenshot(_) | Source::Banner(_)
            )
        };
        self.pictures.retain(|source, _| !is_file(source));
    }
}
