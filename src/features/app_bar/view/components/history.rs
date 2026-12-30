use iced::Element;
use iced::widget::row;

use crate::core::components::{Icon, action_button};
use crate::core::theme::sizes;

pub(super) fn view<'a>(
    dark: bool,
    undo: Option<impl Fn() + 'a>,
    redo: Option<impl Fn() + 'a>,
) -> Element<'a, ()> {
    row![
        action_button(dark, Icon::Undo, "Undo", undo),
        action_button(dark, Icon::Redo, "Redo", redo),
    ]
    .spacing(sizes::NAV_GAP)
    .into()
}
