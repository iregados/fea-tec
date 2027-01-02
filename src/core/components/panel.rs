use iced::{Element, Length, border};
use iced::widget::{Space, container};

use crate::core::theme::{colors, sizes};

pub(crate) fn panel<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
) -> container::Container<'a, M> {
    container(content).style(|theme| container::Style::default().background(colors::get(theme).panel))
}

/// Renders a bordered floating overlay card using panel theme tokens.
pub(crate) fn overlay_card<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
) -> container::Container<'a, M> {
    container(content).padding(sizes::INSET).style(|theme| {
        let palette = colors::get(theme);
        container::Style::default()
            .background(palette.panel)
            .border(
                border::rounded(sizes::TOOL_RADIUS)
                    .width(sizes::DIVIDER)
                    .color(palette.line),
            )
    })
}

pub(crate) fn tool_divider<'a, M: 'a>(width: impl Into<Length>, height: f32) -> Element<'a, M> {
    container(Space::new().width(width).height(height))
        .style(|theme| container::Style::default().background(colors::get(theme).line))
        .into()
}
