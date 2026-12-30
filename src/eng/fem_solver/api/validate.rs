//! Validate proposed edits without committing them or assembling a global system.
use super::super::shell::{ShellMaterial, mitc3p, mitc4p};
use crate::models::{
    geometry::{Axes, Node, Positions, Shell, ShellNodes},
    material::Material,
    shell_property::ShellProperty,
    shell_section::ShellSectionLibrary,
};

/// Use the same length, alignment and orthogonality checks as frame assembly.
pub(crate) fn frame(start: [f64; 3], end: [f64; 3], axes: Axes) -> Option<Axes> {
    crate::eng::frame::frame_length(start, end, axes).map(|_| axes)
}

/// Preserve perimeter order and evaluate the actual MITC formulation at proposed positions.
pub(crate) fn shell(
    shell: &Shell,
    property: Option<&ShellProperty>,
    nodes: &[Node],
    materials: &[Material],
    sections: &ShellSectionLibrary,
    changes: &Positions,
) -> Result<(), &'static str> {
    if shell.nodes.indices().iter().any(|&i| i >= nodes.len()) {
        return Err("Choose existing shell nodes.");
    }
    let thickness = match property.and_then(|p| p.section) {
        Some(id) => sections
            .iter()
            .find(|s| s.id == id)
            .ok_or("Unknown shell section.")?
            .thickness_m(),
        // The MITC geometry validator needs a positive thickness even for an
        // unassigned shell. The unit thickness is only a validation probe.
        None => 1.0,
    };
    if !thickness.is_finite() || thickness <= 0.0 {
        return Err("Enter a finite positive shell thickness in metres.");
    }
    let (young_mpa, poisson) = match property.and_then(|p| p.material) {
        Some(id) => {
            let m = materials.iter().find(|m| m.id == id).ok_or("Unknown shell material.")?;
            (m.young_mpa, m.poisson)
        }
        // Unassigned faces still need geometry checks. Unit MPa and zero Poisson
        // ratio are a validation probe only, never a saved or solved assignment.
        None => (1.0, 0.0),
    };
    let material = ShellMaterial::new(young_mpa, poisson, thickness)
        .ok_or("Choose a valid isotropic shell material.")?;
    let position = |i: usize| changes.get(&i).copied().unwrap_or(nodes[i].position);
    match shell.nodes {
        ShellNodes::Triangle(ids) => mitc3p::stiffness(ids.map(position), shell.local_axes, &material).map(|_| ()),
        ShellNodes::Quad(ids) => mitc4p::stiffness(ids.map(position), shell.local_axes, &material).map(|_| ()),
    }.map_err(|_| "Check shell corner order, geometry, local axes, thickness and material.")
}
