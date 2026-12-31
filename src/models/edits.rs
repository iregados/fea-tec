use super::assignments::{FrameAssignment, Restraint, ShellAssignment};
use super::geometry::{Axes, Frame, FrameId, Node, NodeId, Shell, ShellId, ShellNodes};
use super::load::{FrameLoad, LoadCaseId, NodeLoad, ShellLoad};
use super::utils::EntityStore;

/// Replacement values or removals keyed by entity ID.
pub(crate) type Changes<Id, T> = Vec<(Id, Option<T>)>;

/// Values captured before or after one model edit.
#[derive(Clone, Default, PartialEq)]
pub(crate) struct PropertyDelta {
    pub(crate) nodes: Changes<NodeId, Node>,
    pub(crate) frames: Changes<FrameId, Frame>,
    pub(crate) shells: Changes<ShellId, Shell>,
    pub(crate) frame_properties: Changes<FrameId, FrameAssignment>,
    pub(crate) shell_properties: Changes<ShellId, ShellAssignment>,
    pub(crate) restraints: Changes<NodeId, Restraint>,
    pub(crate) node_loads: Vec<(LoadCaseId, NodeId, Option<NodeLoad>)>,
    pub(crate) frame_loads: Vec<(LoadCaseId, FrameId, Option<FrameLoad>)>,
    pub(crate) shell_loads: Vec<(LoadCaseId, ShellId, Option<ShellLoad>)>,
}

/// Validated coordinate and connectivity updates for surviving objects.
#[derive(Clone, Default)]
pub(crate) struct GeometryPatch {
    pub(crate) positions: EntityStore<NodeId, [f64; 3]>,
    pub(crate) frames: Vec<(FrameId, [NodeId; 2], Axes)>,
    pub(crate) shells: Vec<(ShellId, ShellNodes, Axes)>,
}

/// New nodes, shortened frames and additional segments for a division.
pub(crate) struct DivisionPlan {
    pub(crate) nodes: Vec<(NodeId, Node)>,
    pub(crate) shortened: Vec<(FrameId, Frame)>,
    pub(crate) frames: Vec<(FrameId, FrameId, Frame)>,
}
