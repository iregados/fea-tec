use iced::Element;
use iced::widget::row;

use super::FileAction;
use crate::core::components::{Icon, action_button};
use crate::core::theme::sizes;

pub(super) fn view<'a>(
    dark: bool,
    file: Option<impl Fn(FileAction) + Copy + 'a>,
) -> Element<'a, ()> {
    row![
        action_button(dark, Icon::Open, "Open", file.map(|f| move || f(FileAction::Open))),
        action_button(dark, Icon::Save, "Save", file.map(|f| move || f(FileAction::Save))),
        action_button(dark, Icon::SaveAs, "Save as", file.map(|f| move || f(FileAction::SaveAs))),
    ]
    .spacing(sizes::NAV_GAP)
    .into()
}
