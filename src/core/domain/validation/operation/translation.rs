use crate::models::geometry::{FrameId, NodeId, ShellId};

pub(in crate::core::domain) fn validate_translation(
    nodes: &[NodeId],
    frames: &[FrameId],
    shells: &[ShellId],
    delta: [f64; 3],
) -> Result<(), &'static str> {
    if nodes.is_empty() && frames.is_empty() && shells.is_empty() {
        return Err("Nothing is selected.");
    }
    if !delta.iter().all(|v| v.is_finite()) || delta == [0.0; 3] {
        return Err("Enter a nonzero displacement or choose a different point.");
    }
    Ok(())
}
