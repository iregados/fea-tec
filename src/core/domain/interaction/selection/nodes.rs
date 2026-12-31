use crate::models::state::SelectionBox;

use super::select_geometry::{contains, is_crossing};

/// Tests the node center for enclosure or its circular marker for crossing.
pub(super) fn hit(area: SelectionBox, point: [f64; 2], radius_px: f32) -> bool {
    if !is_crossing(area) {
        return contains(area, point);
    }

    let [x, y] = point.map(|p| p as f32);
    let [right, a] = area.start;
    let [left, b] = area.end;
    let dx = x - x.clamp(left, right);
    let dy = y - y.clamp(a.min(b), a.max(b));
    dx * dx + dy * dy <= radius_px * radius_px
}
