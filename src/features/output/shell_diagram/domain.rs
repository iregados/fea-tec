use crate::eng::post_processor::{self, SolvedCase};
use crate::models::shell_force::{ShellForceComponent, ShellForceView};

pub(super) fn build_view(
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
    let caption = format!("{} {component} · {}", component.name(), result.name());
    Ok(ShellForceView {
        shells,
        min,
        max,
        caption,
        component,
    })
}
