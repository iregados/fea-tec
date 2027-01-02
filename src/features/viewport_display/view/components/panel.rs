use iced::widget::{container, opaque};
use iced::{Element, border};

use crate::core::components::scrollable;
use crate::core::theme::{colors, sizes};

/// Build the bordered panel style for viewport display pills and popovers.
fn panel_style(theme: &iced::Theme) -> container::Style {
    let palette = colors::get(theme);
    container::Style::default()
        .background(palette.panel)
        .border(
            border::rounded(sizes::TOOL_RADIUS)
                .width(sizes::DIVIDER)
                .color(palette.line),
        )
}

/// Wrap a pill toolbar row in an opaque themed frame.
pub(super) fn pill_frame<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> Element<'a, M> {
    opaque(
        container(content)
            .padding(sizes::NAV_GAP)
            .style(panel_style),
    )
}

/// Wrap popover contents in a scrollable, opaque themed card.
pub(super) fn popover_card<'a, M: 'a>(content: Element<'a, M>) -> Element<'a, M> {
    opaque(
        container(scrollable(content))
            .width(sizes::DISPLAY_POPOVER_WIDTH)
            .max_height(sizes::DISPLAY_POPOVER_MAX_HEIGHT)
            .padding(sizes::INSET)
            .style(panel_style),
    )
}
