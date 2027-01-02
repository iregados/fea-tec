use std::sync::Arc;

use crate::models::assignments::{FrameAssignment, Restraint, ShellAssignment};
use crate::models::load::{LoadCase, LoadCaseId, LoadName};
use crate::models::utils::{EntityStore, FrameId, NodeId, ShellId};

/// Read-only collection of nodal restraints.
pub(crate) type RestraintState = Arc<EntityStore<NodeId, Restraint>>;

/// Read-only collection of frame property assignments keyed by frame ID.
pub(crate) type FrameAssignmentState = Arc<EntityStore<FrameId, FrameAssignment>>;

/// Read-only collection of shell property assignments keyed by shell ID.
pub(crate) type ShellAssignmentState = Arc<EntityStore<ShellId, ShellAssignment>>;

/// Read-only collection of load cases and element/node load assignments.
pub(crate) type LoadsState = Arc<EntityStore<LoadCaseId, LoadCase>>;

/// Provides read-only access to live property, restraint and load assignments.
#[derive(Debug, Clone)]
pub(crate) struct AssignmentsState {
    pub(crate) restraints: RestraintState,
    pub(crate) frame_assignments: FrameAssignmentState,
    pub(crate) shell_assignments: ShellAssignmentState,
    pub(crate) loads: LoadsState,
}

impl AssignmentsState {
    /// Copy only the sorted case IDs and names for the load editor.
    pub(in crate::app) fn loads_for_editor(&self) -> Vec<LoadName> {
        self.loads
            .iter_sorted()
            .into_iter()
            .map(|(id, case)| LoadName { id, name: case.name.clone() })
            .collect()
    }
}

/// Report whether the editor must keep this case read-only.
pub(crate) fn is_protected_load(item: &LoadName) -> bool {
    crate::core::domain::load::case::protected(item)
}
