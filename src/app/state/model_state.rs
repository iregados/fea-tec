use super::{AssignmentsState, CreationState, DefinitionsState, GeometryState, SelectionState, ViewportState};
use crate::app::App;

/// Read-only reactive state for the engineering model and its viewport.
#[derive(Debug, Clone)]
pub(crate) struct ModelState {
    pub(crate) revision: u64,
    pub(crate) creation: CreationState,
    pub(crate) geometry: GeometryState,
    pub(crate) definitions: DefinitionsState,
    pub(crate) assignments: AssignmentsState,
    pub(crate) selection: SelectionState,
    pub(crate) viewport: ViewportState,
}

impl App {
    /// Assemble the current model view from its owners.
    pub(crate) fn state(&self) -> ModelState {
        ModelState {
            revision: self.history.revision(),
            creation: self.creation.clone(),
            geometry: self.geometry.clone(),
            definitions: self.definitions.clone(),
            assignments: self.assignments.clone(),
            selection: self.selection.model(),
            viewport: self.viewport(),
        }
    }
}
