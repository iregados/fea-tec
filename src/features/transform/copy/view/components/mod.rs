use iced::Element;

use crate::core::components::{field, input};
use crate::features::transform::{Message, Operation, ViewModel};
use crate::features::transform::shared::view::translation_panel;
use crate::models::state::SelectionState;

pub(in crate::features::transform) fn view<'a>(
    model: &'a ViewModel,
    selection: &SelectionState,
    preview: Option<[f64; 3]>,
) -> Element<'a, Message> {
    let form = model.form();
    let count = field(
        "Number of copies",
        input("1", &form.count).on_input(Message::EditCount),
    );
    translation_panel(model, Operation::Copy, selection, preview, Some(count))
}
