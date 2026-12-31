use crate::eng::post_processor::{self, SolvedCase};
use crate::models::output::forces::shell_force::{ShellForceComponent, ShellForceView};

/// Widens a constant shell force range for display.
pub(crate) fn scale_range(view: &ShellForceView) -> (f64, f64) {
    if (view.max - view.min).abs() <= f64::EPSILON {
        (view.min - 0.5, view.min + 0.5)
    } else {
        (view.min, view.max)
    }
}

/// Names the selected shell result component.
pub(crate) fn component_name(component: ShellForceComponent) -> &'static str {
    match component {
        ShellForceComponent::F11 | ShellForceComponent::F22 | ShellForceComponent::F12 => "Membrane force",
        ShellForceComponent::M11 | ShellForceComponent::M22 => "Bending moment",
        ShellForceComponent::M12 => "Twisting moment",
        ShellForceComponent::V13 | ShellForceComponent::V23 => "Transverse shear",
    }
}

/// Builds the selected shell force view.
pub(crate) fn build_view(
    result: SolvedCase<'_>,
    component: ShellForceComponent,
) -> Result<ShellForceView, String> {
    if !result.has_shells() {
        return Err("There are no shells to display.".to_owned());
    }
    let shells = post_processor::shell_contours(&result, component)
        .map_err(|_| format!("Could not construct the {component} contour."))?;
    let mut min = f64::INFINITY;
    let mut max = f64::NEG_INFINITY;
    for shell in &shells {
        min = min.min(shell.min);
        max = max.max(shell.max);
    }
    if !min.is_finite() || !max.is_finite() {
        return Err(format!("Could not construct the {component} contour."));
    }
    let caption = format!("{} {component} · {}", component_name(component), result.name());
    Ok(ShellForceView {
        shells,
        min,
        max,
        caption,
        component,
    })
}

/// Returns the unit for the shell result component.
pub(crate) fn unit(component: ShellForceComponent) -> &'static str {
    match component {
        ShellForceComponent::F11 | ShellForceComponent::F22 | ShellForceComponent::F12 | ShellForceComponent::V13 | ShellForceComponent::V23 => "kN/m",
        ShellForceComponent::M11 | ShellForceComponent::M22 | ShellForceComponent::M12 => "kN·m/m",
    }
}
