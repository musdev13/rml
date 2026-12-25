//! What can be done with a place on the disk: open it, show it, copy its path,
//! and choose another one.

use std::path::{Path, PathBuf};

use iced::Center;
use iced::widget::row;

use super::button::{icon_button, text_button};
use super::menu::Item;
use super::Element;
use crate::gui::effect::{Do, Effect};
use crate::gui::icons::Icon;
use crate::gui::strings::path as words;
use crate::gui::theme::Ui;
use crate::gui::widgets::feedback::Kind;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Act {
    /// A folder, in the file manager.
    Open(PathBuf),
    /// The folder that holds a file.
    Show(PathBuf),
    Copy(PathBuf),
}

impl Act {
    pub fn effect<M: Send + 'static>(self) -> Effect<M> {
        match self {
            Self::Open(dir) => Do::Open(dir).into(),
            Self::Show(file) => {
                let dir = file.parent().map(Path::to_path_buf);
                Do::Open(dir.unwrap_or(file)).into()
            }
            Self::Copy(path) => {
                let text = path.display().to_string();
                Effect::from(Do::Run(iced::clipboard::write(text)))
                    .and_all(Effect::toast(Kind::Info, words::COPIED))
            }
        }
    }
}

/// "Open folder" and "Copy path" for a folder that is managed.
pub fn folder<'a, M: Clone + 'a>(
    ui: &'a Ui,
    dir: &Path,
    on: impl Fn(Act) -> M,
) -> Element<'a, M> {
    let open = text_button(ui, words::OPEN)
        .icon(Icon::Folder)
        .ghost()
        .small()
        .on_press(on(Act::Open(dir.to_path_buf())));
    let copy = on(Act::Copy(dir.to_path_buf()));
    row![open, icon_button(ui, Icon::Copy, words::COPY, true, copy)]
        .spacing(4)
        .align_y(Center)
        .into()
}

/// The same as two small buttons, for a row.
pub fn small<'a, M: Clone + 'a>(ui: &'a Ui, act: Act, on: impl Fn(Act) -> M) -> Element<'a, M> {
    let (word, path) = match &act {
        Act::Open(path) => (words::OPEN, path.clone()),
        Act::Show(path) | Act::Copy(path) => (words::SHOW, path.clone()),
    };
    row![
        icon_button(ui, Icon::Folder, word, true, on(act)),
        icon_button(ui, Icon::Copy, words::COPY, true, on(Act::Copy(path))),
    ]
    .spacing(2)
    .into()
}

/// The entries of a menu for a file.
pub fn file_items<'a, M>(file: &Path, on: impl Fn(Act) -> M) -> [Item<'a, M>; 2] {
    let show = on(Act::Show(file.to_path_buf()));
    let copy = on(Act::Copy(file.to_path_buf()));
    [
        Item::Do(Icon::Folder, words::SHOW, show),
        Item::Do(Icon::Copy, words::COPY, copy),
    ]
}

/// The entries of a menu for a folder.
pub fn folder_items<'a, M>(dir: &Path, on: impl Fn(Act) -> M) -> [Item<'a, M>; 2] {
    let open = on(Act::Open(dir.to_path_buf()));
    let copy = on(Act::Copy(dir.to_path_buf()));
    [
        Item::Do(Icon::Folder, words::OPEN, open),
        Item::Do(Icon::Copy, words::COPY, copy),
    ]
}

/// A field for a path with the button that opens the picker.
pub fn with_browse<'a, M: Clone + 'a>(
    ui: &'a Ui,
    field: impl Into<Element<'a, M>>,
    browse: M,
) -> Element<'a, M> {
    let button = text_button(ui, words::BROWSE).on_press(browse);
    row![field.into(), button]
        .spacing(8)
        .align_y(Center)
        .into()
}
