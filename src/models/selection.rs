use super::utils::{FrameId, NodeId, ShellId};

/// Selectable geometry identified by its stable ID.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Object {
    Node(NodeId),
    Frame(FrameId),
    Shell(ShellId),
}

/// An action that changes or cancels a selection.
#[derive(Clone)]
pub(crate) enum Intent {
    Click,
    Cancel,
    Escape,
}
