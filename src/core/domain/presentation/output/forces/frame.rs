use crate::eng::post_processor::{self, SolvedCase};
use crate::models::output::forces::frame_force::{FrameDiagram, FrameForceComponent, FrameForceView};

/// Names the selected frame force or moment component.
pub(crate) fn component_name(component: FrameForceComponent) -> &'static str {
    match component {
        FrameForceComponent::P => "Axial force",
        FrameForceComponent::V2 | FrameForceComponent::V3 => "Shear force",
        FrameForceComponent::T => "Torsional moment",
        FrameForceComponent::M2 | FrameForceComponent::M3 => "Bending moment",
    }
}

// Avoid magnifying round-off in unloaded components (kN or kN·m).
const ZERO_RESULT_TOL: f64 = 1e-9;

/// Scales the frame diagram to its peak magnitude.
fn display_scale(frames: &[FrameDiagram], ratio: f64) -> f64 {
    let mut longest = 0.0_f64;
    let mut peak = 0.0_f64;
    for frame in frames {
        if let (Some(first), Some(last)) = (frame.samples.first(), frame.samples.last()) {
            let [a, b] = [first.position, last.position];
            longest = longest.max((a[0] - b[0]).hypot(a[1] - b[1]).hypot(a[2] - b[2]));
        }
        for sample in &frame.samples {
            peak = peak.max(sample.value.abs());
        }
    }
    if longest > 0.0 && peak > ZERO_RESULT_TOL {
        let scale = longest * ratio / peak;
        if scale.is_finite() { scale } else { 0.0 }
    } else {
        0.0
    }
}

/// Builds the selected frame force diagram.
pub(crate) fn build_view(
    result: SolvedCase<'_>,
    component: FrameForceComponent,
    ratio: f64,
) -> Result<FrameForceView, String> {
    if !result.has_frames() {
        return Err("There are no frames to display.".to_owned());
    }
    let frames = post_processor::frame_diagrams(&result, component)
        .map_err(|_| format!("Could not construct the {component} diagram."))?;
    let scale = display_scale(&frames, ratio);
    let name = result.name();
    let caption = format!("{} {component} · {name}", component_name(component));
    Ok(FrameForceView {
        frames,
        scale,
        caption,
        component,
    })
}

/// Returns the unit for a frame force or moment.
pub(crate) fn unit(component: FrameForceComponent) -> &'static str {
    match component {
        FrameForceComponent::P | FrameForceComponent::V2 | FrameForceComponent::V3 => "kN",
        FrameForceComponent::T | FrameForceComponent::M2 | FrameForceComponent::M3 => "kN·m",
    }
}
