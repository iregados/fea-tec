use iced::Element;
use iced::widget::row;

use super::{Message, Mode, ViewAction, ViewModel};
use crate::core::components::{Icon, icon_button};
use crate::core::theme::sizes;

pub(super) fn view<'a>(dark: bool, model: &'a ViewModel) -> Element<'a, Message> {
    let selected = model.mode();
    let nav = |icon, tip, action| {
        icon_button(dark, icon, tip, false, || {}).map(move |()| Message::View(action))
    };
    row![
        icon_button(
            dark,
            Icon::Orbit,
            "Orbit by left drag • Shift + middle drag anytime",
            selected == Some(Mode::Orbit),
            || {},
        )
        .map(|()| Message::ToggleMode(Mode::Orbit)),
        icon_button(
            dark,
            Icon::Pan,
            "Pan by left drag • Middle drag anytime",
            selected == Some(Mode::Pan),
            || {},
        )
        .map(|()| Message::ToggleMode(Mode::Pan)),
        nav(Icon::ZoomOut, "Zoom out • Scroll down", ViewAction::Zoom(-1.0)),
        nav(Icon::ZoomIn, "Zoom in • Scroll up", ViewAction::Zoom(1.0)),
        nav(Icon::Reset, "Reset view and fit model", ViewAction::Reset),
        nav(Icon::Xy, "XY plane • Top", ViewAction::Xy),
        nav(Icon::Xz, "XZ plane • Front", ViewAction::Xz),
        nav(Icon::Yz, "YZ plane • Right", ViewAction::Yz),
    ]
    .spacing(sizes::NAV_GAP)
    .into()
}
