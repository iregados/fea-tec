use super::{Axes, NodeId};

/// Ordered corner nodes of a triangle or quadrilateral whose winding defines the shell normal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum ShellNodes {
    Triangle([NodeId; 3]),
    Quad([NodeId; 4]),
}

/// A surface element with ordered corners, local axes and a rotation angle.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Shell {
    pub(crate) label: String,
    pub(crate) nodes: ShellNodes,
    pub(crate) local_axes: Axes,
    pub(crate) angle_deg: f64,
}

/// Holds the corners picked so far and validation feedback while drawing a shell.
#[derive(Debug, Default, Clone)]
pub(crate) struct PendingShell {
    pub(crate) corners: Vec<NodeId>,
    pub(crate) error: Option<&'static str>,
}
