use iced::Element;
use iced::widget::row;

use super::{Mode, ViewAction, ViewModel};
use crate::core::components::{Icon, icon_button};
use crate::core::theme::sizes;

pub(super) fn view<'a>(
    dark: bool,
    model: &'a ViewModel,
    on_view: impl Fn(ViewAction) + Copy + 'a,
) -> Element<'a, ()> {
    let selected = model.mode().get();
    row![
        icon_button(dark, Icon::Orbit, "Orbit by left drag • Shift + middle drag anytime",
            selected == Some(Mode::Orbit), || model.toggle(Mode::Orbit)),
        icon_button(dark, Icon::Pan, "Pan by left drag • Middle drag anytime",
            selected == Some(Mode::Pan), || model.toggle(Mode::Pan)),
        icon_button(dark, Icon::ZoomOut, "Zoom out • Scroll down", false, move || on_view(ViewAction::Zoom(-1.0))),
        icon_button(dark, Icon::ZoomIn, "Zoom in • Scroll up", false, move || on_view(ViewAction::Zoom(1.0))),
        icon_button(dark, Icon::Reset, "Reset view and fit model", false, move || on_view(ViewAction::Reset)),
        icon_button(dark, Icon::Xy, "XY plane • Top", false, move || on_view(ViewAction::Xy)),
        icon_button(dark, Icon::Xz, "XZ plane • Front", false, move || on_view(ViewAction::Xz)),
        icon_button(dark, Icon::Yz, "YZ plane • Right", false, move || on_view(ViewAction::Yz)),
    ]
    .spacing(sizes::NAV_GAP)
    .into()
}
