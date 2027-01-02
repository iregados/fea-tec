use iced::widget::{button, text, tooltip};
use iced::{Element, Fill};

use super::tooltip::with_hint;
use crate::core::theme::sizes;

/// Render a themed close button with a hover hint.
pub(crate) fn close_button<'a, M: Clone + 'a>(on_close: impl Fn() -> M + 'a) -> Element<'a, M> {
    let dismiss = button(text("×").size(sizes::WINDOW_GLYPH).center().width(Fill).height(Fill))
        .width(sizes::BUTTON_HEIGHT)
        .height(sizes::BUTTON_HEIGHT)
        .padding(sizes::GLYPH_PADDING)
        .style(button::text)
        .on_press_with(on_close);
    with_hint(dismiss, "Close", tooltip::Position::Bottom)
}
