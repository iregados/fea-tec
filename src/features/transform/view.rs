use iced::Element;

use super::{copy, divide, r#move};
use crate::app::state::GeometryState;
use crate::app::state::SelectionState;

pub(crate) use super::shared::view::{Message, ViewModel};

pub(crate) fn divide_view<'a>(
    model: &'a ViewModel,
    geometry: &GeometryState,
    selected: &[crate::models::FrameId],
) -> Element<'a, Message> {
    divide::divide_view(&model.division, geometry, selected).map(|msg| match msg {
        divide::Message::ChooseMethod(m) => Message::ChooseDivideMethod(m),
        divide::Message::EditDivision(v) => Message::EditDivision(v),
        divide::Message::Submit => Message::SubmitDivide,
    })
}

pub(crate) fn move_view<'a>(
    model: &'a ViewModel,
    selection: &SelectionState,
    preview: Option<[f64; 3]>,
) -> Element<'a, Message> {
    r#move::view::view(model, selection, preview)
}

pub(crate) fn copy_view<'a>(
    model: &'a ViewModel,
    selection: &SelectionState,
    preview: Option<[f64; 3]>,
) -> Element<'a, Message> {
    copy::view::view(model, selection, preview)
}
