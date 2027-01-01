use super::assignments::{FrameAssignment, Restraint, ShellAssignment};
use super::geometry::{Frame, FrameId, Node, NodeId, Shell, ShellId};
use super::load::{FrameLoad, LoadCaseId, NodeLoad, ShellLoad};


/// Replacement values or removals keyed by entity ID.
pub(crate) type Changes<Id, T> = Vec<(Id, Option<T>)>;

/// Values captured before or after one model edit.
#[derive(Clone, Default, PartialEq)]
pub(crate) struct ActionDelta {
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
