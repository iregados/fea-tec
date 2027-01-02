use iced::widget::{column, container, opaque, row, text};
use iced::{Alignment, Element, Fill, border};

use super::super::view_model::{Notification, ViewModel};
use crate::core::components::{close_button, scrollable};
use crate::core::theme::{colors, sizes, typography};

/// Stack notifications at the bottom right, keeping the newest card in view.
pub(crate) fn panel(model: &ViewModel) -> Option<Element<'_, u64>> {
    let items = model.notifications();
    if items.is_empty() {
        return None;
    }

    let cards = column(items.iter().map(notification_card)).spacing(sizes::FIELD_GAP);

    Some(
        container(scrollable(cards).anchor_bottom())
            .padding(sizes::CONTROL_GAP)
            .align_right(Fill)
            .align_bottom(Fill)
            .into(),
    )
}

/// Render a dismissible message with a border indicating its severity.
fn notification_card(item: &Notification) -> Element<'_, u64> {
    let id = item.id;
    let error = item.error;
    let close = close_button(move || id);
    let message = text(item.message.as_str()).size(typography::NORMAL).width(Fill);
    let body = container(scrollable(message))
        .width(Fill)
        .max_height(sizes::NOTIFICATION_BODY_HEIGHT);
    let card = container(row![body, close].align_y(Alignment::Center).spacing(sizes::TOOL_GAP))
        .width(sizes::NOTIFICATION_WIDTH)
        .padding(sizes::INSET)
        .style(move |theme| {
            let palette = colors::get(theme);
            let border_color = if error { palette.error } else { palette.accent };
            container::Style::default()
                .background(palette.panel)
                .border(border::rounded(sizes::TOOL_RADIUS).width(sizes::DIVIDER).color(border_color))
        });

    opaque(card)
}
