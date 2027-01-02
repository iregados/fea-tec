use iced::widget::row;
use iced::{Alignment, Element, Fill};

use super::super::{Message, ViewModel};
use super::{analysis, files, history, model_tools, navigation};
use crate::core::components::{Icon, action_button, panel, tool_divider};
use crate::core::theme::sizes;

pub(crate) fn view<'a, M: 'a>(
    dark: bool,
    model: &'a ViewModel,
    file_enabled: bool,
    (can_undo, can_redo): (bool, bool),
    (locked, post): (bool, Option<(bool, bool)>),
    map_msg: impl Fn(Message) -> M + Copy + 'a,
) -> Element<'a, M> {
    let (icon, hint) = if locked {
        (Icon::Locked, "Unlock model and delete .h5 results")
    } else {
        (Icon::Unlocked, "Model unlocked")
    };
    let unlock = (locked && file_enabled).then_some(|| Message::Unlock);
    let locker = action_button(dark, icon, hint, unlock).map(map_msg);
    let divider = || tool_divider(sizes::DIVIDER, sizes::ICON);
    panel(
        row![
            files::view(dark, file_enabled).map(map_msg),
            divider(),
            history::view(dark, can_undo, can_redo).map(map_msg),
            divider(),
            navigation::view(dark, model).map(map_msg),
            divider(),
            model_tools::view(dark).map(map_msg),
            divider(),
            row![locker, analysis::view(dark, post).map(map_msg)].spacing(sizes::NAV_GAP),
        ]
        .align_y(Alignment::Center)
        .spacing(sizes::HEADER_GAP)
        .wrap(),
    )
    .width(Fill)
    .padding(sizes::HEADER_PADDING)
    .into()
}
