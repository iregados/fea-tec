use iced::widget::{Space, container, mouse_area, stack};
use iced::{Element, Fill, mouse::Interaction};

use super::super::view_model::{Message, PanelEdge};
use crate::core::theme::sizes;

/// Place the model tree’s resize handle on its right edge.
pub(crate) fn tree_panel<'a, M: 'a>(
    width: f32,
    content: Element<'a, M>,
    on_message: impl Fn(Message) -> M + Copy + 'a,
) -> Element<'a, M> {
    panel(PanelEdge::Tree, width, content, on_message)
}

/// Place the properties panel’s resize handle on its left edge.
pub(crate) fn properties_panel<'a, M: 'a>(
    width: f32,
    content: Element<'a, M>,
    on_message: impl Fn(Message) -> M + Copy + 'a,
) -> Element<'a, M> {
    panel(PanelEdge::Properties, width, content, on_message)
}

/// Attach a draggable handle to the inner edge of a sidebar.
fn panel<'a, M: 'a>(
    edge: PanelEdge,
    width: f32,
    content: Element<'a, M>,
    on_message: impl Fn(Message) -> M + 'a,
) -> Element<'a, M> {
    let handle: Element<'_, Message> = mouse_area(Space::new().width(sizes::SIDEBAR_HANDLE).height(Fill))
        .interaction(Interaction::ResizingHorizontally)
        .on_press(Message::SetDragging(Some(edge)))
        .on_release(Message::SetDragging(None))
        .into();
    let handle = handle.map(on_message);
    let handle = match edge {
        PanelEdge::Tree => container(handle).align_right(Fill).into(),
        PanelEdge::Properties => handle,
    };
    stack![content, handle].width(width).height(Fill).into()
}
