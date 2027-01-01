use std::sync::Arc;

use crate::models::utils::{FrameId, NodeId, ShellId};

/// Read-only selected geometry IDs.
#[derive(Clone, Debug)]
pub(crate) struct SelectionState {
    /// Sorted IDs in the current geometry.
    pub(crate) nodes: Arc<Vec<NodeId>>,
    pub(crate) frames: Arc<Vec<FrameId>>,
    pub(crate) shells: Arc<Vec<ShellId>>,
}

impl SelectionState {
    pub(crate) fn is_empty(&self) -> bool {
        self.nodes.is_empty() && self.frames.is_empty() && self.shells.is_empty()
    }
}
