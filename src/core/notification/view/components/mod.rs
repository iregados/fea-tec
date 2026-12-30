use iced::widget::{button, column, container, opaque, row, text};
use iced::{Alignment, Element, Fill, border};

use super::view_model::Notification;
use crate::core::components::scrollable;
use crate::core::theme::{colors, sizes, typography};

pub(super) fn panel<'a>(
    items: Vec<Notification>,
    dismiss: impl Fn(u64) + Copy + 'a,
) -> Element<'a, ()> {
    let cards = column(items.into_iter().map(|item| card(item, dismiss))).spacing(sizes::FIELD_GAP);

    container(cards)
        .padding(sizes::CONTROL_GAP)
        .align_right(Fill)
        .align_bottom(Fill)
        .into()
}

fn card<'a>(item: Notification, dismiss: impl Fn(u64) + Copy + 'a) -> Element<'a, ()> {
    let id = item.id;
    let error = item.error;
    let close = button(text("×").size(sizes::WINDOW_GLYPH).center().width(Fill).height(Fill))
        .width(sizes::BUTTON_HEIGHT)
        .height(sizes::BUTTON_HEIGHT)
        .padding(sizes::GLYPH_PADDING)
        .style(button::text)
        .on_press_with(move || dismiss(id));
    let body = container(scrollable(text(item.message.to_string()).size(typography::NORMAL).width(Fill)))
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
