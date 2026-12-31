use std::sync::Arc;

use crate::models::geometry::{Frame, Node, Shell};
use crate::models::utils::{EntityStore, FrameId, NodeId, ShellId};

/// Read-only collection of nodes keyed by node ID.
pub(crate) type Nodes = Arc<EntityStore<NodeId, Node>>;

/// Read-only collection of frames keyed by frame ID.
pub(crate) type Frames = Arc<EntityStore<FrameId, Frame>>;

/// Read-only collection of shells keyed by shell ID.
pub(crate) type Shells = Arc<EntityStore<ShellId, Shell>>;

/// Provides read-only access to live geometry collections.
#[derive(Debug, Clone)]
pub(crate) struct GeometryState {
    pub(crate) nodes: Nodes,
    pub(crate) frames: Frames,
    pub(crate) shells: Shells,
}
