use crate::eng::post_processor::{self, SolvedCase};
use crate::models::deformed::{DeformedShape, DeformedView};

/// Magnify only the display copy, including bending between stationary nodes.
pub(super) fn display_scale(shape: &DeformedShape, ratio: f64) -> f64 {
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

pub(super) fn build_view(
    result: SolvedCase<'_>,
    ratio: f64,
) -> Result<DeformedView, String> {
    let shape = post_processor::deformed_shape(&result)
        .map_err(|_| "Could not construct the deformed shape.".to_owned())?;
    let scale = display_scale(&shape, ratio);
    let name = result.name();
    let caption = format!("Deformed shape · {name}");
    Ok(DeformedView { shape, displacements: result.into_displacements(), scale, caption })
}
