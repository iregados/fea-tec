use crate::models::geometry::{NodeId, ShellNodes};

/// Maps each shell corner while preserving its order.
pub(in super::super) fn map_corners(nodes: ShellNodes, f: impl FnMut(NodeId) -> NodeId) -> ShellNodes {
    match nodes {
        ShellNodes::Triangle(ids) => ShellNodes::Triangle(ids.map(f)),
        ShellNodes::Quad(ids) => ShellNodes::Quad(ids.map(f)),
    }
}
