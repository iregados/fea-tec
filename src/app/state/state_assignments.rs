use std::sync::Arc;

use crate::models::assignments::{FrameAssignment, Restraint, ShellAssignment};
use crate::models::load::{LoadCase, LoadCaseId};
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
