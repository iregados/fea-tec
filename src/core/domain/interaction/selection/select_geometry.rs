use std::collections::HashMap;

use crate::models::geometry::{FrameId, NodeId, ShellId};
use crate::models::state::{GeometryState, SelectionBox};
use crate::models::viewport::Visibility;

use super::{frames, nodes, shells, hits::collect_hits};

/// A right-to-left drag includes objects that touch the box.
pub(crate) fn is_crossing(area: SelectionBox) -> bool {
    area.end[0] < area.start[0]
}

/// Checks whether a projected point lies on or inside the box.
pub(super) fn contains(area: SelectionBox, [x, y]: [f64; 2]) -> bool {
    let [a, b] = area.start;
    let [c, d] = area.end;
    (a.min(c)..=a.max(c)).contains(&(x as f32))
        && (b.min(d)..=b.max(d)).contains(&(y as f32))
}

/// Selects geometry within or crossing the selection box.
pub(crate) fn select(
    area: SelectionBox,
    (visible, radius_px): (Visibility, f32),
    geometry: &GeometryState,
    selected: (&[NodeId], &[FrameId], &[ShellId]),
    project: impl Fn([f64; 3]) -> [f64; 2],
    frame_half_width: f64,
) -> (Vec<NodeId>, Vec<FrameId>, Vec<ShellId>) {
    let nodes = &geometry.nodes;
    let frames = &geometry.frames;
    let shells = &geometry.shells;

    // Project each node once, keeping positions only for visible geometry that needs them.
    let cache = (visible.frames && !frames.is_empty()) || (visible.shells && !shells.is_empty());
    let mut points = HashMap::with_capacity(if cache { nodes.len() } else { 0 });
    let projected = nodes.iter().map(|(id, node)| {
        let point = project(node.position);
        if cache {
            points.insert(id, point);
        }
        (id, point)
    });

    let node_hits = collect_hits(projected, selected.0, visible.nodes, |point| {
        nodes::hit(area, point, radius_px)
    });
    let frame_hits = collect_hits(frames.iter(), selected.1, visible.frames, |frame| {
        let [a, b] = frame.nodes;
        frames::hit(area, points[&a], points[&b], frame_half_width)
    });
    let shell_hits = collect_hits(shells.iter(), selected.2, visible.shells, |shell| {
        shells::hit(area, shell.nodes, |id| points[&id])
    });
    (node_hits, frame_hits, shell_hits)
}
