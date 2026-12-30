use iced::Element;
use iced::widget::row;

use super::Dialog;
use crate::core::components::{Icon, action_button, icon_button, toggle_icon_button};
use crate::core::theme::sizes;

pub(super) fn view<'a>(
    dark: bool,
    locker: Element<'a, ()>,
    post: Option<(bool, bool)>,
    open: impl Fn(Dialog) + Copy + 'a,
    clear: impl Fn() + 'a,
) -> Element<'a, ()> {
    let (deformed_active, diagram_active) = post.unwrap_or((false, false));
    row![
        locker,
        icon_button(dark, Icon::Play, "Run analysis", false, move || open(Dialog::Run)),
        action_button(dark, Icon::ClearView, "Clear view",
            (deformed_active || diagram_active).then_some(clear)),
        toggle_icon_button(dark, Icon::Deformed, "Deformed shape", deformed_active,
            post.map(|_| move || open(Dialog::Deformed))),
        toggle_icon_button(dark, Icon::Diagram, "Element diagrams", diagram_active,
            post.map(|_| move || open(Dialog::Diagram))),
    ]
    .spacing(sizes::NAV_GAP)
    .into()
}
