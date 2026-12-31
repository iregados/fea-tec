use iced::widget::{Space, button, column, row, text};
use iced::{Alignment, Element, Fill, border};

use super::panel::tool_divider;
use crate::core::theme::{colors, sizes, typography};

pub(crate) fn accordion<'a, M: Clone + 'a>(
    title: impl iced::widget::text::IntoFragment<'a>,
    expanded: bool,
    on_toggle: impl Fn() -> M + 'a,
    body: impl Into<Element<'a, M>>,
) -> Element<'a, M> {
    let indicator = if expanded { "−" } else { "+" };
    let header = button(
        row![
            text(title).size(typography::SMALL),
            Space::new().width(Fill),
            text(indicator).size(typography::SMALL),
        ]
        .align_y(Alignment::Center),
    )
    .width(Fill)
    .padding(sizes::ACCORDION_HEADER_PADDING)
    .style(header_style)
    .on_press_with(on_toggle);

    let top = column![header, tool_divider(Fill, sizes::DIVIDER)];
    let mut section = column![top].spacing(sizes::FIELD_GAP);
    if expanded {
        section = section.push(body);
    }
    section.into()
}

fn header_style(theme: &iced::Theme, status: button::Status) -> button::Style {
    let palette = colors::get(theme);
    let background = match status {
        button::Status::Pressed => Some(palette.tool_pressed.into()),
        button::Status::Hovered => Some(palette.tool_hover.into()),
        _ => None,
    };
    let text_color = if matches!(status, button::Status::Hovered | button::Status::Pressed) {
        palette.text
    } else {
        palette.muted
    };
    button::Style {
        background,
        text_color,
        border: border::rounded(sizes::TOOL_RADIUS),
        ..Default::default()
    }
}
