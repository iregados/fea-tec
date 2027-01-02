use iced::Element;
use iced::widget::row;

use super::super::Message;
use super::super::super::domain::FileAction;
use crate::core::components::{Icon, action_button};
use crate::core::theme::sizes;

pub(super) fn view<'a>(dark: bool, enabled: bool) -> Element<'a, Message> {
    let btn = |icon, label, action| {
        action_button(dark, icon, label, enabled.then_some(move || Message::File(action)))
    };
    row![
        btn(Icon::Open, "Open", FileAction::Open),
        btn(Icon::Save, "Save", FileAction::Save),
        btn(Icon::SaveAs, "Save as", FileAction::SaveAs),
    ]
    .spacing(sizes::NAV_GAP)
    .into()
}
