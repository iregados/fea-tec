use crate::models::output::deformed::DeformedShape;

/// Scales deformation using the longest element span and peak displacement across frames and shells.
pub(crate) fn display_scale(shape: &DeformedShape, ratio: f64) -> f64 {
    let mut longest = 0.0_f64;
    let mut peak = 0.0_f64;
    for frame in &shape.frames {
        longest = longest.max(frame.length_m);
        peak = peak.max(frame.max.value_m);
    }
    for shell in &shape.shells {
        longest = longest.max(shell.max_edge_m);
        peak = peak.max(shell.peak_displacement_m);
    }
    let scale = (longest * ratio / peak).max(1.0);
    if scale.is_finite() { scale } else { 1.0 }
}

