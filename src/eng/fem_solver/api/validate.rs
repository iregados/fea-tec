//! Validate proposed edits without committing them or assembling a global system.
use crate::models::geometry::Axes;

/// Use the same length, alignment and orthogonality checks as frame assembly.
pub(crate) fn frame(start: [f64; 3], end: [f64; 3], axes: Axes) -> Option<Axes> {
    super::super::frame::frame_length(start, end, axes).map(|_| axes)
}
