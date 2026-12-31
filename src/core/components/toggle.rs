use iced::widget::{Space, button, checkbox, container, row, text};
use iced::{Alignment, Element, Padding, border};

use crate::core::theme::{colors, sizes, typography};

pub(crate) fn toggle<'a, Message: 'a>(
    label: impl Into<String>,
    checked: bool,
    on_toggle: impl Fn(bool) -> Message + 'a,
) -> Element<'a, Message> {
    checkbox(checked)
        .size(sizes::CHECKBOX)
        .spacing(sizes::CHECKBOX_SPACING)
        .text_size(typography::NORMAL)
        .label(label.into())
        .on_toggle(on_toggle)
        .into()
}

pub(crate) fn tri_toggle<'a, M: Clone + 'a>(
    label: &'a str,
    state: Option<bool>,
    on_toggle: impl Fn(bool) -> M + 'a,
) -> Element<'a, M> {
    if let Some(checked) = state {
        return toggle(label, checked, on_toggle);
    }

    let dash = container(Space::new().width(sizes::CHECKBOX_DASH_WIDTH).height(sizes::TAB_INDICATOR))
        .style(|theme| container::Style::default().background(colors::get(theme).accent));

    let indicator = container(dash)
        .width(sizes::CHECKBOX)
        .height(sizes::CHECKBOX)
        .center_x(sizes::CHECKBOX)
        .center_y(sizes::CHECKBOX)
        .style(|theme| {
            let palette = colors::get(theme);
            container::Style {
                background: Some(palette.tool_active.into()),
                border: border::rounded(sizes::CHECKBOX_RADIUS)
                    .width(sizes::TOOL_BORDER)
                    .color(palette.accent),
                ..Default::default()
            }
        });

    button(
        row![indicator, text(label).size(typography::NORMAL)]
            .spacing(sizes::CHECKBOX_SPACING)
            .align_y(Alignment::Center),
    )
    .padding(Padding::ZERO)
    .style(|theme, _status| button::Style {
        background: None,
        text_color: colors::get(theme).text,
        ..Default::default()
    })
    .on_press_with(move || on_toggle(true))
    .into()
}
