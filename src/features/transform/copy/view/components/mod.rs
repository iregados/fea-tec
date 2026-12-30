use iced::Element;

use crate::core::components::{field, input};
use crate::features::transform::{Operation, Translation, ViewModel};
use crate::features::transform::shared::view::translation_panel;
use crate::models::selection::SelectionModel;

pub(in crate::features::transform) fn view<'a>(
    model: &'a ViewModel,
    selection: &SelectionModel,
    preview: Option<[f64; 3]>,
    apply: impl Fn(Translation, [f64; 3]) -> Result<(), &'static str> + 'a,
) -> Element<'a, ()> {
    let state = model.form();
    let count = field(
        "Number of copies",
        input("1", &state.lock_ref().count).on_input(|value| model.count(value)),
    );
    translation_panel(model, Operation::Copy, selection, preview, Some(count), apply)
}
