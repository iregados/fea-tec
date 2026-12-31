use iced::Element;
use iced::widget::row;

use super::Message;
use crate::core::components::{Icon, action_button};
use crate::core::theme::sizes;

pub(super) fn view<'a>(dark: bool, can_undo: bool, can_redo: bool) -> Element<'a, Message> {
    row![
        action_button(dark, Icon::Undo, "Undo", can_undo.then_some(|| {}))
            .map(|()| Message::Undo),
        action_button(dark, Icon::Redo, "Redo", can_redo.then_some(|| {}))
            .map(|()| Message::Redo),
    ]
    .spacing(sizes::NAV_GAP)
    .into()
}
