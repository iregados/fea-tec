use super::{Axes, NodeId};

/// A frame connecting two ordered nodes with local axes and a roll angle.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Frame {
    pub(crate) label: String,
    pub(crate) nodes: [NodeId; 2],
    pub(crate) local_axes: Axes,
    pub(crate) roll_deg: f64,
}

/// Holds the start node and validation feedback while drawing a frame.
#[derive(Debug, Default, Clone)]
pub(crate) struct PendingFrame {
    pub(crate) start: Option<NodeId>,
    pub(crate) error: Option<&'static str>,
}
