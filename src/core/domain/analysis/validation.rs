use crate::models::{ProjectSnapshot, assignments::PropertyAssignment};

/// Check every element, including those with no assignment record.
pub(crate) fn assignments(model: &ProjectSnapshot) -> Result<(), String> {
    for (id, frame) in model.frames.iter() {
        require_section_and_material("frame", &frame.label, model.frame_properties.get(id))?;
    }
    for (id, shell) in model.shells.iter() {
        require_section_and_material("shell", &shell.label, model.shell_properties.get(id))?;
    }
    Ok(())
}

/// Ensures an element has both a section and a material assigned.
fn require_section_and_material<S>(
    kind: &str,
    label: &str,
    assignment: Option<&PropertyAssignment<S>>,
) -> Result<(), String> {
    if assignment.is_none_or(|p| p.section.is_none()) {
        return Err(format!("Assign a section to {kind} {label} before running analysis."));
    }
    if assignment.is_none_or(|p| p.material.is_none()) {
        return Err(format!("Assign a material to {kind} {label} before running analysis."));
    }
    Ok(())
}
