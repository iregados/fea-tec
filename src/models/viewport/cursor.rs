use crate::models::{FrameId, NodeId, ShellId};

/// Describes the viewport cursor position and any snapped node or hovered element.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ViewportCursor {
    pub(crate) screen: [f32; 2],
    pub(crate) world: Option<[f64; 3]>,
    pub(crate) node: Option<NodeId>,
    pub(crate) frame: Option<FrameId>,
    pub(crate) shell: Option<ShellId>,
}
