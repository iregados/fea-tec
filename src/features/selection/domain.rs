use crate::models::selection::SelectionBox;

pub(super) fn select(
    area: SelectionBox,
    (visible, radius_px): (crate::models::visibility::Visibility, f32),
    geometry: &crate::models::geometry::Geometry,
    selected: (&[usize], &[usize], &[usize]),
    project: impl Fn([f64; 3]) -> [f64; 2],
    crosses: impl Fn(SelectionBox, [f64; 2], [f64; 2]) -> bool,
) -> (Vec<usize>, Vec<usize>, Vec<usize>) {
    let nodes = geometry.nodes.lock_ref();
    let frames = geometry.frames.lock_ref();
    let shells = geometry.shells.lock_ref();
    let [x, y] = area.start;
    let [u, v] = area.end;
    let (left, right) = (x.min(u), x.max(u));
    let (top, bottom) = (y.min(v), y.max(v));
    let inside = |[px, py]: [f64; 2]| {
        (left..=right).contains(&(px as f32)) && (top..=bottom).contains(&(py as f32))
    };
    // Selections follow geometry order, so merge prior hits during the scan.
    let mut selected_nodes = selected.0.iter().copied().peekable();
    let mut selected_frames = selected.1.iter().copied().peekable();
    let mut selected_shells = selected.2.iter().copied().peekable();
    let cache_points = !frames.is_empty() || !shells.is_empty();
    let mut points = Vec::with_capacity(if cache_points { nodes.len() } else { 0 });
    let node_hits = nodes.iter().enumerate().filter_map(|(index, node)| {
        let point = project(node.position);
        let [px, py] = point.map(|p| p as f32);
        if cache_points {
            points.push(point);
        }
        if selected_nodes.next_if_eq(&index).is_some() {
            return Some(index);
        }
        if !visible.nodes {
            return None;
        }
        let hit = if u < x {
            // Crossing includes any part of the circular marker.
            let dx = px - px.clamp(left, right);
            let dy = py - py.clamp(top, bottom);
            dx * dx + dy * dy <= radius_px * radius_px
        } else {
            inside(point)
        };
        hit.then_some(index)
    }).collect();
    let frame_hits = frames.iter().enumerate().filter_map(|(index, frame)| {
        let [i, j] = frame.nodes;
        if selected_frames.next_if_eq(&index).is_some() {
            return Some(index);
        }
        if !visible.frames {
            return None;
        }
        let (a, b) = (points[i], points[j]);
        let hit = if u < x {
            crosses(area, a, b)
        } else {
            inside(a) && inside(b)
        };
        hit.then_some(index)
    }).collect();
    let shell_hits = shells.iter().enumerate().filter_map(|(index, shell)| {
        if selected_shells.next_if_eq(&index).is_some() {
            return Some(index);
        }
        if !visible.shells {
            return None;
        }
        let hit = if u < x {
            area.crosses_shell(shell.nodes, &points)
        } else {
            shell.nodes.indices().iter().all(|&i| inside(points[i]))
        };
        hit.then_some(index)
    }).collect();
    (node_hits, frame_hits, shell_hits)
}
