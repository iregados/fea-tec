use iced::widget::{button, column, container, opaque, row, text};
use iced::{Alignment, Element, Fill, border};

use super::super::view_model::{Notification, ViewModel};
use crate::core::components::scrollable;
use crate::core::theme::{colors, sizes, typography};

pub(crate) fn panel(model: &ViewModel) -> Option<Element<'_, u64>> {
    let items = model.current();
    if items.is_empty() {
        return None;
    }

    let cards = column(items.iter().map(card)).spacing(sizes::FIELD_GAP);

    Some(
        container(cards)
            .padding(sizes::CONTROL_GAP)
            .align_right(Fill)
            .align_bottom(Fill)
            .into(),
    )
}

fn card(item: &Notification) -> Element<'_, u64> {
    let id = item.id;
    let error = item.error;
    let close = button(text("×").size(sizes::WINDOW_GLYPH).center().width(Fill).height(Fill))
        .width(sizes::BUTTON_HEIGHT)
        .height(sizes::BUTTON_HEIGHT)
        .padding(sizes::GLYPH_PADDING)
        .style(button::text)
        .on_press(id);
    let body = container(scrollable(text(item.message.clone()).size(typography::NORMAL).width(Fill)))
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
