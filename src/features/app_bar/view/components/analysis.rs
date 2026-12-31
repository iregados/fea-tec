use iced::Element;
use iced::widget::row;

use super::{Dialog, Message, ViewAction};
use crate::core::components::{Icon, action_button, icon_button, toggle_icon_button};
use crate::core::theme::sizes;

pub(super) fn view<'a, M: 'a>(
    dark: bool,
    locker: Element<'a, M>,
    post: Option<(bool, bool)>,
    map_msg: impl Fn(Message) -> M + Copy + 'a,
) -> Element<'a, M> {
    let (deformed_active, diagram_active) = post.unwrap_or((false, false));
    row![
        locker,
        icon_button(dark, Icon::Play, "Run analysis", false, || {})
            .map(move |()| map_msg(Message::Open(Dialog::Run))),
        action_button(
            dark,
            Icon::ClearView,
            "Clear view",
            (deformed_active || diagram_active).then_some(|| {}),
        )
        .map(move |()| map_msg(Message::View(ViewAction::ClearResults))),
        toggle_icon_button(
            dark,
            Icon::Deformed,
            "Deformed shape",
            deformed_active,
            post.map(|_| || {}),
        )
        .map(move |()| map_msg(Message::Open(Dialog::Deformed))),
        toggle_icon_button(
            dark,
            Icon::Diagram,
            "Element diagrams",
            diagram_active,
            post.map(|_| || {}),
        )
        .map(move |()| map_msg(Message::Open(Dialog::Diagram))),
    ]
    .spacing(sizes::NAV_GAP)
    .into()
}
