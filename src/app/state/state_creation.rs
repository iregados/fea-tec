use crate::models::geometry::{PendingFrame, PendingNode, PendingShell};

/// Uncommitted geometry shared by the creation panel and viewport.
#[derive(Debug, Clone)]
pub(crate) struct CreationState {
    pub(crate) node: PendingNode,
    pub(crate) frame: PendingFrame,
    pub(crate) shell: PendingShell,
}
