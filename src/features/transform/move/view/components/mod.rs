use iced::Element;

use crate::features::transform::{Operation, Translation, ViewModel};
use crate::features::transform::shared::view::translation_panel;
use crate::models::selection::SelectionModel;

pub(in crate::features::transform) fn view<'a>(
    model: &'a ViewModel,
    selection: &SelectionModel,
    preview: Option<[f64; 3]>,
    apply: impl Fn(Translation, [f64; 3]) -> Result<(), &'static str> + 'a,
) -> Element<'a, ()> {
    translation_panel(model, Operation::Move, selection, preview, None, apply)
}
