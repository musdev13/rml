//! Choosing an icon among pictures of them: the default, the blocks that come
//! with `rml` and the files of the icons directory, which `--icon` takes too.

use std::path::PathBuf;

use iced::widget::{column, container, row, stack};
use iced::{Center, Fill};

use super::button::surface;
use super::{Element, border, icon, picture, slot, tip};
use crate::gui::icons::Icon;
use crate::gui::images::{Images, Picture, block};
use crate::gui::strings;
use crate::gui::theme::Ui;
use crate::shared::images::Source;
use crate::shared::text::sanitize;

/// The side of the cell of one icon.
const CELL: f32 = 56.0;
/// The grid scrolls beyond this height.
const HEIGHT: f32 = 232.0;

/// The icons there are to choose from.
#[derive(Clone, Debug, Default)]
pub struct Icons {
    /// Of the icons directory: the name, the name to show and the file.
    own: Vec<(String, String, PathBuf)>,
}

impl Icons {
    /// Reads the icons directory; to be called in the background.
    pub fn read() -> Self {
        let own = rmlib::core::icons::names().into_iter().filter_map(|name| {
            let file = rmlib::core::icons::find(&name)?;
            Some((sanitize(&name), name, file))
        });
        Self {
            own: own.map(|(shown, name, file)| (name, shown, file)).collect(),
        }
    }

    /// The pictures to load, with `Do::Image`.
    pub fn pictures(&self) -> impl Iterator<Item = Source> {
        self.own.iter().map(|own| Source::File(own.2.clone()))
    }

    /// The picture of the icon `name`; without one, that of no icon.
    pub fn picture<'a>(&'a self, images: &'a Images, name: Option<&str>) -> &'a Picture {
        let Some(name) = name else {
            return block(rmlib::core::icons::UNKNOWN);
        };
        let own = self.own.iter().find(|own| own.0 == name);
        let own = own.and_then(|own| images.get(&Source::File(own.2.clone())));
        own.unwrap_or_else(|| block(name))
    }
}

/// To be called in the background before `name` is given to something: a block
/// that comes with `rml` is put into the icons directory if it is not there.
pub fn ensure(name: &str) -> std::io::Result<()> {
    let file = format!("{name}.png");
    let builtin = crate::icons::DEFAULTS.iter().any(|d| d.0 == file);
    if builtin && rmlib::core::icons::find(name).is_none() {
        crate::icons::install(false)?;
    }
    Ok(())
}

/// Tiles in rows that wrap; `None` is the default.
pub fn icon_grid<'a, M: Clone + 'a>(
    ui: &'a Ui,
    images: &'a Images,
    icons: &'a Icons,
    chosen: Option<&str>,
    on_choose: impl Fn(Option<String>) -> M,
) -> Element<'a, M> {
    let tile = |name: Option<&str>, label: &'a str, content: &Picture| {
        let on = chosen == name;
        let cell = slot(ui, CELL, picture(content, CELL));
        let (frame, mark, ink) = (ui.c.accent, ui.c.accent, ui.c.on_accent);
        let radius = ui.size.radius;
        let framed = container(cell).padding(3).style(move |_| container::Style {
            border: iced::Border {
                width: if on { 2.0 } else { 0.0 },
                ..border(frame, radius)
            },
            ..container::Style::default()
        });
        let check = on.then(|| {
            let mark = container(icon(Icon::Check, 12.0, ink))
                .center(18)
                .style(move |_| container::Style {
                    background: Some(mark.into()),
                    border: super::rounded(9.0),
                    ..container::Style::default()
                });
            container(mark).align_right(Fill).align_bottom(Fill)
        });
        let content = stack![framed]
            .push(check.map_or_else(|| Element::from(iced::widget::space()), Into::into));
        let press = Some(on_choose(name.map(str::to_string)));
        let button = surface(ui, content, None, radius, press).width(iced::Shrink);
        tip(ui, button, label, iced::widget::tooltip::Position::Top)
    };
    let mut tiles = vec![tile(
        None,
        strings::icon_default(),
        icons.picture(images, None),
    )];
    for (file, _) in crate::icons::DEFAULTS {
        let name = file.trim_end_matches(".png");
        // The unknown block is what the default looks like
        let unknown = name == rmlib::core::icons::UNKNOWN;
        if !unknown && icons.own.iter().all(|own| own.0 != name) {
            tiles.push(tile(Some(name), name, icons.picture(images, Some(name))));
        }
    }
    let own = icons.own.iter();
    for (name, shown, _) in own.filter(|own| own.0 != rmlib::core::icons::UNKNOWN) {
        tiles.push(tile(Some(name), shown, icons.picture(images, Some(name))));
    }
    let grid = row(tiles).spacing(4).align_y(Center).wrap();
    let grid = container(super::dialog::scroll(ui, grid)).max_height(HEIGHT);
    let hint = icons.own.is_empty().then(|| {
        let dir = rmlib::core::icons::icons_dir();
        let dir = crate::shared::library::short(&dir);
        ui.small(strings::icons_hint(&sanitize(&dir)))
            .color(ui.c.text_quiet)
    });
    column![grid, hint].spacing(6).into()
}
