use std::collections::HashSet;

use super::util;
use crate::core::domain::form_validate;
use crate::models::edits::Changes;
use crate::models::properties::PropertyPatch;
use crate::models::geometry::{
    Axes, EntityStore, GLOBAL_AXES, Node, NodeId, Shell, ShellId, ShellNodes,
};

/// Choose an unused shell label.
pub(crate) fn default_label(shells: &EntityStore<ShellId, Shell>) -> String {
    util::default_label(shells.values().map(|shell| shell.label.as_str()))
}

/// Yield available shell labels.
pub(in crate::core::domain) fn unused_labels(
    shells: &EntityStore<ShellId, Shell>,
) -> impl Iterator<Item = String> + '_ {
    util::unused_labels(shells.values().map(|shell| shell.label.as_str()))
}

/// Returns the shell's corner node IDs in perimeter order.
pub(crate) fn corner_ids(corners: &ShellNodes) -> &[NodeId] {
    match corners {
        ShellNodes::Triangle(ids) => ids,
        ShellNodes::Quad(ids) => ids,
    }
}

/// Compares faces independently of perimeter order without changing stored winding.
pub(in crate::core::domain) fn shell_key(mut corners: ShellNodes) -> ShellNodes {
    match &mut corners {
        ShellNodes::Triangle(ids) => ids.sort_unstable(),
        ShellNodes::Quad(ids) => ids.sort_unstable(),
    }
    corners
}

/// Counts corners across all shells.
pub(crate) fn corner_count(shells: &EntityStore<ShellId, Shell>) -> usize {
    shells.values().map(|s| corner_ids(&s.nodes).len()).sum()
}

/// Averages the positions of a shell's corners.
pub(crate) fn corner_average(shell: &Shell, nodes: &EntityStore<NodeId, Node>) -> [f64; 3] {
    let ids = corner_ids(&shell.nodes);
    let mut sum = [0.0; 3];
    for &id in ids {
        let position = nodes.get(id).expect("valid shell node").position;
        for (total, coordinate) in sum.iter_mut().zip(position) {
            *total += coordinate;
        }
    }
    sum.map(|total| total / ids.len() as f64)
}

/// Resolves proposed positions and aligns the perimeter winding with axis 3.
pub(crate) fn orient_shell(
    corners: ShellNodes,
    angle: f64,
    position: impl Fn(NodeId) -> Option<[f64; 3]>,
) -> Result<(ShellNodes, Axes), &'static str> {
    if !angle.is_finite() {
        return Err("Enter a finite shell rotation.");
    }
    let position = |id| position(id).ok_or("Choose existing shell nodes.");
    // Use the natural tangents at the midsurface center, including on warped quads.
    let (r, s) = match corners {
        ShellNodes::Triangle([a, b, c]) => {
            let (a, b, c) = (position(a)?, position(b)?, position(c)?);
            (std::array::from_fn(|i| b[i] - a[i]), std::array::from_fn(|i| c[i] - a[i]))
        }
        ShellNodes::Quad([a, b, c, d]) => {
            let (a, b, c, d) = (position(a)?, position(b)?, position(c)?, position(d)?);
            (
                std::array::from_fn(|i| ((b[i] - a[i]) + (c[i] - d[i])) * 0.25),
                std::array::from_fn(|i| ((d[i] - a[i]) + (c[i] - b[i])) * 0.25),
            )
        }
    };
    let (axes, reverse) = shell_local_axes(r, s, angle)
        .ok_or("Check shell corner order and geometry.")?;
    let corners = if reverse {
        match corners {
            ShellNodes::Triangle([a, b, c]) => ShellNodes::Triangle([a, c, b]),
            ShellNodes::Quad([a, b, c, d]) => ShellNodes::Quad([a, d, c, b]),
        }
    } else {
        corners
    };
    Ok((corners, axes))
}

/// Builds a shell using current or proposed corner positions.
pub(crate) fn shell(
    label: String,
    nodes: ShellNodes,
    angle_deg: f64,
    position: impl Fn(NodeId) -> Option<[f64; 3]>,
) -> Result<Shell, &'static str> {
    if label.trim().is_empty() {
        return Err("Enter a shell label.");
    }
    let (nodes, local_axes) = orient_shell(nodes, angle_deg, position)?;
    Ok(Shell { label, nodes, angle_deg, local_axes })
}

/// Combine shell label and angle edits with orientation changes from moving nodes.
pub(crate) fn resolve_shell_geometry_changes(
    nodes: &EntityStore<NodeId, Node>,
    shells: &EntityStore<ShellId, Shell>,
    selected: &[ShellId],
    edits: &PropertyPatch,
    positions: &EntityStore<NodeId, [f64; 3]>,
    moved: Changes<ShellId, Shell>,
    mut capture: impl FnMut(ShellId, &Shell, Shell),
) -> Result<(), &'static str> {
    let edited = if edits.label.is_some() || edits.shell_angle.is_some() {
        selected
    } else {
        &[]
    };
    for &id in edited {
        let old = shells.get(id).ok_or("Select an existing shell.")?;
        let label = match &edits.label {
            Some(value) => form_validate::shell::validate_label(id, value, shells)?,
            None => old.label.clone(),
        };
        let angle = edits.shell_angle.unwrap_or(old.angle_deg);
        let updated = shell(label, old.nodes, angle, |node| {
            positions.get(node).copied().or_else(|| nodes.get(node).map(|n| n.position))
        })?;
        if updated != *old {
            capture(id, old, updated);
        }
    }
    if !moved.is_empty() {
        let edited: HashSet<_> = edited.iter().copied().collect();
        for (id, updated) in moved {
            if edited.contains(&id) {
                continue;
            }
            let old = shells.get(id).ok_or("Select an existing shell.")?;
            capture(id, old, updated.ok_or("A move cannot remove a shell.")?);
        }
    }
    Ok(())
}

/// Computes the oriented half-thickness extrusion vector for a shell.
pub(crate) fn shell_extrusion_offset(
    shell: &Shell,
    thickness_m: f64,
    nodes: &EntityStore<NodeId, Node>,
) -> Option<[f32; 3]> {
    let half = thickness_m * 0.5;
    let ids = match shell.nodes {
        ShellNodes::Triangle([a, b, c]) => [a, b, c, c],
        ShellNodes::Quad(ids) => ids,
    };
    let [a, b, c, d] = [
        nodes.get(ids[0])?.position,
        nodes.get(ids[1])?.position,
        nodes.get(ids[2])?.position,
        nodes.get(ids[3])?.position,
    ];
    let diag1 = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let diag2 = [d[0] - b[0], d[1] - b[1], d[2] - b[2]];
    let normal = unit(cross(diag1, diag2))?;
    let offset = normal.map(|v| (v * half) as f32);
    (offset != [0.0; 3]).then_some(offset)
}

/// Computes the cross product of two vectors.
fn cross([a, b, c]: [f64; 3], [x, y, z]: [f64; 3]) -> [f64; 3] {
    [b * z - c * y, c * x - a * z, a * y - b * x]
}

/// Normalizes a vector with a valid length.
fn unit(v: [f64; 3]) -> Option<[f64; 3]> {
    let length = v[0].hypot(v[1]).hypot(v[2]);
    if !length.is_finite() || length == 0.0 {
        return None;
    }
    Some(v.map(|x| x / length))
}

/// Returns the basis and whether axis 3 opposes the supplied tangents' normal.
fn shell_local_axes(r: [f64; 3], s: [f64; 3], angle: f64) -> Option<(Axes, bool)> {
    let mut normal = unit(cross(r, s))?;
    // Allow roundoff in the dimensionless direction cosines of vertical walls.
    const VERTICAL_TOL: f64 = 64.0 * f64::EPSILON;
    let vertical = normal[2].abs() <= VERTICAL_TOL;
    let reverse = if vertical {
        // Fix the wall normal toward -Y, or +X for a wall in the YZ plane.
        if normal[1].abs() <= VERTICAL_TOL { normal[0] < 0.0 } else { normal[1] > 0.0 }
    } else {
        normal[2] < 0.0
    };
    if reverse {
        normal = normal.map(|v| -v);
    }
    // Project +Z onto vertical walls and +X onto all other shells.
    let reference = if vertical { GLOBAL_AXES[2] } else { GLOBAL_AXES[0] };
    let y = unit(cross(normal, reference))?;
    let x = cross(y, normal);
    let (sin, cos) = angle.to_radians().sin_cos();
    let first = std::array::from_fn(|i| cos * x[i] + sin * y[i]);
    Some(([first, cross(normal, first), normal], reverse))
}
