use iced::Element;
use iced::widget::row;

use super::super::Message;
use super::super::super::domain::Dialog;
use crate::core::components::{Icon, icon_button};
use crate::core::theme::sizes;

pub(super) fn view<'a>(dark: bool) -> Element<'a, Message> {
    let btn = |icon, tip, dialog| {
        icon_button(dark, icon, tip, false, move || Message::Open(dialog))
    };
    row![
        btn(Icon::Material, "Create material", Dialog::Material),
        btn(Icon::FrameSection, "Create frame section", Dialog::FrameSection),
        btn(Icon::ShellSection, "Create shell section", Dialog::ShellSection),
        btn(Icon::LoadNames, "Load names", Dialog::Load),
    ]
    .spacing(sizes::NAV_GAP)
    .into()
}
