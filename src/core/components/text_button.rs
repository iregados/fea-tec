use iced::widget::{Button, button, text};

use super::style::muted_button_style;
use crate::core::theme::{sizes, typography};

pub(crate) fn text_button<'a, M: 'a>(label: impl text::IntoFragment<'a>) -> Button<'a, M> {
    button(text(label).size(typography::NORMAL).height(iced::Fill).center())
        .padding(sizes::BUTTON_PADDING)
        .clip(true)
        .height(sizes::BUTTON_HEIGHT)
}

pub(crate) fn muted_button<'a, M: 'a>(label: impl text::IntoFragment<'a>) -> Button<'a, M> {
    text_button(label).style(muted_button_style)
}
