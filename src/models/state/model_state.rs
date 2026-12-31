use super::{AssignmentsState, CreationState, DefinitionsState, GeometryState, SelectionState, ViewportState};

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
