use iced::Element;

use super::{Operation, copy, divide, r#move};
use crate::models::state::GeometryState;
use crate::models::state::SelectionState;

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

pub(crate) fn view<'a>(
    model: &'a ViewModel,
    op: Operation,
    selection: &SelectionState,
    preview: Option<[f64; 3]>,
) -> Element<'a, Message> {
    match op {
        Operation::Move => r#move::view::view(model, selection, preview),
        Operation::Copy => copy::view::view(model, selection, preview),
    }
}
