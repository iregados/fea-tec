mod analysis;
mod files;
mod history;
mod model_tools;
mod navigation;

use iced::widget::row;
use iced::{Alignment, Element, Fill};

use super::super::domain::{Dialog, FileAction, Mode, ViewAction};
use super::{Message, ViewModel};
use crate::core::components::{panel, tool_divider};
use crate::core::theme::sizes;

pub(crate) fn view<'a, M: 'a>(
    dark: bool,
    model: &'a ViewModel,
    file_enabled: bool,
    (can_undo, can_redo): (bool, bool),
    (locker, post): (Element<'a, M>, Option<(bool, bool)>),
    map_msg: impl Fn(Message) -> M + Copy + 'a,
) -> Element<'a, M> {
    let divider = || tool_divider(sizes::DIVIDER, sizes::ICON).map(move |()| map_msg(Message::Undo));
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
            analysis::view(dark, locker, post, map_msg),
        ]
        .align_y(Alignment::Center)
        .spacing(sizes::HEADER_GAP)
        .wrap(),
    )
    .width(Fill)
    .padding(sizes::HEADER_PADDING)
    .into()
}
