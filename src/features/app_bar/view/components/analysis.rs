use iced::Element;
use iced::widget::row;

use super::super::Message;
use super::super::super::domain::{Dialog, ViewAction};
use crate::core::components::{Icon, action_button, icon_button, toggle_icon_button};
use crate::core::theme::sizes;

pub(super) fn view<'a>(dark: bool, post: Option<(bool, bool)>) -> Element<'a, Message> {
    let (deformed_active, diagram_active) = post.unwrap_or((false, false));
    row![
        icon_button(dark, Icon::Play, "Run analysis", false, || Message::Open(Dialog::Run)),
        action_button(
            dark,
            Icon::ClearView,
            "Clear view",
            (deformed_active || diagram_active).then_some(|| Message::View(ViewAction::ClearResults)),
        ),
        toggle_icon_button(
            dark,
            Icon::Deformed,
            "Deformed shape",
            deformed_active,
            post.map(|_| || Message::Open(Dialog::Deformed)),
        ),
        toggle_icon_button(
            dark,
            Icon::Diagram,
            "Element diagrams",
            diagram_active,
            post.map(|_| || Message::Open(Dialog::Diagram)),
        ),
    ]
    .spacing(sizes::NAV_GAP)
    .into()
}
