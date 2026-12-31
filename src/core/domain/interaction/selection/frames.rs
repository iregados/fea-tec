use crate::models::state::SelectionBox;

use super::select_geometry::{contains, is_crossing};

/// Tests frame overlap or containment of both endpoints.
pub(super) fn hit(area: SelectionBox, a: [f64; 2], b: [f64; 2], half_width: f64) -> bool {
    if is_crossing(area) {
        crosses_frame(area, a, b, half_width)
    } else {
        contains(area, a) && contains(area, b)
    }
}

/// Tests inclusive box overlap with a flat-ended frame in logical pixels.
pub(crate) fn crosses_frame(
    area: SelectionBox,
    a: [f64; 2],
    b: [f64; 2],
    half_width: f64,
) -> bool {
    let [x, y] = area.start.map(f64::from);
    let [u, v] = area.end.map(f64::from);
    let (hx, hy) = ((u - x).abs() * 0.5, (v - y).abs() * 0.5);
    let (cx, cy) = ((a[0] + b[0] - x - u) * 0.5, (a[1] + b[1] - y - v) * 0.5);
    let (dx, dy) = ((b[0] - a[0]) * 0.5, (b[1] - a[1]) * 0.5);
    // Cheap rejection before computing the frame's orientation.
    if cx.abs() > hx + dx.abs() + half_width || cy.abs() > hy + dy.abs() + half_width {
        return false;
    }
    let length = (dx * dx + dy * dy).sqrt();
    if length == 0.0 {
        return cx.abs() <= hx && cy.abs() <= hy;
    }
    // Separating axis theorem: both box axes, then the frame tangent and normal.
    let (tx, ty) = (dx / length, dy / length);
    cx.abs() <= hx + dx.abs() + half_width * ty.abs()
        && cy.abs() <= hy + dy.abs() + half_width * tx.abs()
        && (cx * tx + cy * ty).abs() <= length + hx * tx.abs() + hy * ty.abs()
        && (cy * tx - cx * ty).abs() <= half_width + hx * ty.abs() + hy * tx.abs()
}
