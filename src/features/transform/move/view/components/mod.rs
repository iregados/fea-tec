use iced::Element;

use crate::features::transform::{Message, ViewModel};
use crate::features::transform::shared::view::translation_panel;
use crate::app::state::SelectionState;

pub(in crate::features::transform) fn view<'a>(
    model: &'a ViewModel,
    selection: &SelectionState,
    preview: Option<[f64; 3]>,
) -> Element<'a, Message> {
    translation_panel(model, "Move", selection, preview, None)
}
