//! Parts of forms: settings in rows, a box with a command, a slider, lines of text.

use iced::widget::{checkbox, column, container, row, slider, space, text_editor};
use iced::{Border, Center, Fill};

use super::button::{icon_button, surface};
use super::{Element, border, rounded, rule, slot};
use crate::gui::icons::Icon;
use crate::gui::strings;
use crate::gui::theme::Ui;

/// The width of the column beside a form.
pub const SIDE: f32 = 320.0;

/// A form and what stands beside it; below it in a narrow window.
pub fn split<'a, M: 'a>(ui: &Ui, main: Element<'a, M>, side: Element<'a, M>) -> Element<'a, M> {
    if ui.page_width() > 700.0 {
        let width = if ui.page_width() > 830.0 { SIDE } else { 256.0 };
        row![container(main).width(Fill), container(side).width(width)]
            .spacing(24)
            .into()
    } else {
        column![main, side].spacing(24).into()
    }
}

/// A name and what it means, and the control that sets it.
pub fn setting<'a, M: 'a>(
    ui: &Ui,
    name: &'a str,
    about: impl iced::widget::text::IntoFragment<'a>,
    control: impl Into<Element<'a, M>>,
    wrong: Option<String>,
) -> Element<'a, M> {
    let words = column![
        ui.text(name).font(ui.fonts.medium),
        ui.small(about).color(ui.c.text_muted)
    ]
    .spacing(2);
    let wrong = wrong.map(|text| ui.small(text).color(ui.c.error.text));
    let control = column![control.into(), wrong].spacing(4);
    let content: Element<'a, M> = if ui.page_width() > 830.0 {
        row![
            container(words).width(Fill),
            container(control).width(Fill).align_right(Fill)
        ]
        .spacing(24)
        .align_y(Center)
        .into()
    } else {
        column![words, control].spacing(8).into()
    };
    container(content)
        .padding([ui.size.row_y + 4.0, 0.0])
        .into()
}

/// Settings with lines between them.
pub fn settings<'a, M: 'a>(ui: &Ui, rows: Vec<Element<'a, M>>) -> Element<'a, M> {
    let mut content = Vec::new();
    for one in rows {
        if !content.is_empty() {
            content.push(rule(ui));
        }
        content.push(one);
    }
    column(content).into()
}

/// A raised ground for what belongs together.
pub fn card<'a, M: 'a>(ui: &Ui, content: impl Into<Element<'a, M>>) -> Element<'a, M> {
    let (raised, radius) = (ui.c.raised, ui.size.radius_large());
    container(content)
        .width(Fill)
        .padding(16)
        .style(move |_| container::Style {
            background: Some(raised.into()),
            border: rounded(radius),
            ..container::Style::default()
        })
        .into()
}

/// The command of a terminal, with a button that copies it.
pub fn command<'a, M: Clone + 'a>(ui: &'a Ui, line: String, copy: M) -> Element<'a, M> {
    let (ground, edge, radius) = (ui.c.sunken, ui.c.line, ui.size.radius);
    let text = ui
        .sized(line, ui.sm())
        .font(ui.fonts.mono)
        .wrapping(iced::widget::text::Wrapping::WordOrGlyph)
        .width(Fill);
    let copy = icon_button(ui, Icon::Copy, strings::copy_command(), true, copy);
    let boxed = container(row![text, copy].spacing(8).align_y(Center))
        .padding([8, 12])
        .style(move |_| container::Style {
            background: Some(ground.into()),
            border: border(edge, radius),
            ..container::Style::default()
        });
    let name = ui
        .sized(strings::in_terminal(), ui.sm())
        .font(ui.fonts.medium);
    column![name, boxed].spacing(6).into()
}

/// A whole number on a line, with its value beside it.
pub fn range<'a, M: Clone + 'a>(
    ui: &Ui,
    from: u32,
    to: u32,
    value: u32,
    shown: String,
    on_change: impl Fn(u32) -> M + 'a,
) -> Element<'a, M> {
    let c = ui.c;
    let line =
        slider(from..=to, value.clamp(from, to), on_change).style(move |_, _| slider::Style {
            rail: slider::Rail {
                backgrounds: (c.control.into(), c.line.into()),
                width: 4.0,
                border: rounded(2.0),
            },
            handle: slider::Handle {
                shape: slider::HandleShape::Circle { radius: 8.0 },
                background: c.text.into(),
                border_width: 2.0,
                border_color: c.control,
            },
        });
    let shown = container(ui.text(shown)).align_right(64);
    row![line, shown].spacing(12).align_y(Center).into()
}

pub fn check<'a, M: 'a>(
    ui: &Ui,
    label: impl iced::widget::text::IntoFragment<'a>,
    on: bool,
    on_toggle: impl Fn(bool) -> M + 'a,
) -> Element<'a, M> {
    let c = ui.c;
    let radius = ui.size.radius_small().min(4.0);
    checkbox(on)
        .label(label)
        .size(18)
        .spacing(8)
        .font(ui.fonts.normal)
        .text_size(ui.md())
        .on_toggle(on_toggle)
        .style(move |_, _| checkbox::Style {
            background: if on { c.control } else { c.sunken }.into(),
            icon_color: c.on_control,
            border: border(if on { c.control } else { c.line_strong }, radius),
            text_color: Some(c.text),
        })
        .into()
}

/// Several lines of text.
pub fn lines<'a, M: Clone + 'a>(
    ui: &Ui,
    placeholder: &'a str,
    content: &'a text_editor::Content,
    on_action: impl Fn(text_editor::Action) -> M + 'a,
) -> Element<'a, M> {
    let c = ui.c;
    let radius = ui.size.radius;
    text_editor(content)
        .placeholder(placeholder)
        .on_action(on_action)
        .font(ui.fonts.mono)
        .size(ui.sm())
        .min_height(56.0)
        .padding(10)
        .style(move |_, status| text_editor::Style {
            background: c.sunken.into(),
            border: Border {
                color: match status {
                    text_editor::Status::Focused { .. } => c.focus,
                    text_editor::Status::Hovered => c.text_quiet,
                    _ => c.line_strong,
                },
                width: 1.0,
                radius: radius.into(),
            },
            placeholder: c.text_quiet,
            value: c.text,
            selection: c.accent.scale_alpha(0.5),
        })
        .into()
}

/// A row of a list to choose from: the chosen one has a ground and a mark.
pub fn choice_row<'a, M: Clone + 'a>(
    ui: &Ui,
    content: impl Into<Element<'a, M>>,
    chosen: bool,
    press: M,
) -> Element<'a, M> {
    let ground = chosen.then_some(ui.c.hover);
    let tab = ui.c.tab;
    let mark = container(space().width(3).height(Fill)).style(move |_| {
        if chosen {
            container::background(tab)
        } else {
            container::Style::default()
        }
    });
    let content = surface(
        ui,
        container(content).padding([ui.size.row_y, 10.0]),
        ground,
        0.0,
        Some(press),
    );
    row![mark, content].height(iced::Shrink).into()
}

/// An empty cell with a mark in it, for what has no picture.
pub fn mark_slot<'a, M: 'a>(ui: &Ui, size: f32, shape: Icon) -> Element<'a, M> {
    slot(ui, size, super::icon(shape, size / 2.0, ui.c.text_muted))
}
