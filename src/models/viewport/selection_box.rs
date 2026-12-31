use crate::models::state::ViewportState;

/// Logical pixels relative to the viewport center, positive right and down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SelectionBox {
    pub(crate) start: [f32; 2],
    pub(crate) end: [f32; 2],
}

impl ViewportState {
    /// Read both corners at event time so a click uses the latest cursor.
    pub(crate) fn selection_box(&self) -> Option<SelectionBox> {
        Some(SelectionBox {
            start: self.selection_start?,
            end: self.cursor?.screen,
        })
    }
}
