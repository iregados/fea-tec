use crate::core::domain::geometry::shell::corner_ids;
use crate::models::geometry::{NodeId, ShellNodes};
use crate::models::state::SelectionBox;

use super::select_geometry::{contains, is_crossing};

/// Tests shell overlap or containment of every corner.
pub(super) fn hit(
    area: SelectionBox,
    nodes: ShellNodes,
    node_pos: impl Fn(NodeId) -> [f64; 2],
) -> bool {
    if is_crossing(area) {
        crosses_shell(area, nodes, node_pos)
    } else {
        corner_ids(&nodes).iter().all(|&id| contains(area, node_pos(id)))
    }
}

/// Tests box or point overlap using the shell's A–C diagonal.
pub(crate) fn crosses_shell(
    area: SelectionBox,
    nodes: ShellNodes,
    node_pos: impl Fn(NodeId) -> [f64; 2],
) -> bool {
    let [x, y] = area.start.map(f64::from);
    let [u, v] = area.end.map(f64::from);
    let (left, right) = (x.min(u), x.max(u));
    let (top, bottom) = (y.min(v), y.max(v));
    let overlaps = |[i, j, k]: [NodeId; 3]| {
        let [a, b, c] = [node_pos(i), node_pos(j), node_pos(k)];
        // Separating axes are the two box axes and each triangle edge normal.
        if a[0].min(b[0]).min(c[0]) > right || a[0].max(b[0]).max(c[0]) < left
            || a[1].min(b[1]).min(c[1]) > bottom || a[1].max(b[1]).max(c[1]) < top
        {
            return false;
        }
        [(a, b, c), (b, c, a), (c, a, b)].into_iter().all(|(p, q, r)| {
            let nx = p[1] - q[1];
            let ny = q[0] - p[0];
            let opposite = nx * (r[0] - p[0]) + ny * (r[1] - p[1]);
            let center = nx * ((left + right) * 0.5 - p[0])
                + ny * ((top + bottom) * 0.5 - p[1]);
            let extent = (nx.abs() * (right - left) + ny.abs() * (bottom - top)) * 0.5;
            center - extent <= opposite.max(0.0) && center + extent >= opposite.min(0.0)
        })
    };
    match nodes {
        ShellNodes::Triangle(ids) => overlaps(ids),
        ShellNodes::Quad([a, b, c, d]) => overlaps([a, b, c]) || overlaps([a, c, d]),
    }
}
