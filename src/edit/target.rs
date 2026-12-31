use crate::models::state::{AssignmentsState, DefinitionsState, GeometryState};

/// Borrow the live engineering stores for one edit or replay.
pub(crate) struct Target<'a> {
    pub(crate) geometry: &'a mut GeometryState,
    pub(crate) definitions: &'a mut DefinitionsState,
    pub(crate) assignments: &'a mut AssignmentsState,
}
