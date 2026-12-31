use iced::Element;

use crate::features::transform::{Message, Operation, ViewModel};
use crate::features::transform::shared::view::translation_panel;
use crate::models::state::SelectionState;

pub(in crate::features::transform) fn view<'a>(
    model: &'a ViewModel,
    selection: &SelectionState,
    preview: Option<[f64; 3]>,
) -> Element<'a, Message> {
    translation_panel(model, Operation::Move, selection, preview, None)
}
