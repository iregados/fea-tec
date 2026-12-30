use iced::Element;
use iced::widget::row;

use super::Dialog;
use crate::core::components::{Icon, icon_button};
use crate::core::theme::sizes;

pub(super) fn view<'a>(
    dark: bool,
    open: impl Fn(Dialog) + Copy + 'a,
) -> Element<'a, ()> {
    row![
        icon_button(dark, Icon::Material, "Create material", false, move || open(Dialog::Material)),
        icon_button(dark, Icon::FrameSection, "Create frame section", false, move || open(Dialog::FrameSection)),
        icon_button(dark, Icon::ShellSection, "Create shell section", false, move || open(Dialog::ShellSection)),
        icon_button(dark, Icon::LoadNames, "Load names", false, move || open(Dialog::Load)),
    ]
    .spacing(sizes::NAV_GAP)
    .into()
}
