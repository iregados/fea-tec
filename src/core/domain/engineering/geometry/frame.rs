use std::collections::HashSet;

use super::util;
use crate::core::domain::{form_validate, operation_validate::delete};
use crate::models::definitions::frame_section::{FrameSection, FrameSectionId};
use crate::models::edits::Changes;
use crate::models::geometry::{Axes, EntityStore, Frame, FrameId, GLOBAL_AXES, Node, NodeId};
use crate::models::properties::PropertyPatch;

pub(crate) fn default_label(frames: &EntityStore<FrameId, Frame>) -> String {
    util::default_label(frames.values().map(|frame| frame.label.as_str()))
}

pub(in crate::core::domain) fn unused_labels(
    frames: &EntityStore<FrameId, Frame>,
) -> impl Iterator<Item = String> + '_ {
    util::unused_labels(frames.values().map(|frame| frame.label.as_str()))
}

/// Builds a frame using the current or proposed endpoint positions.
pub(crate) fn frame(
    label: String,
    nodes: [NodeId; 2],
    roll_deg: f64,
    position: impl Fn(NodeId) -> Option<[f64; 3]>,
) -> Result<Frame, &'static str> {
    let [Some(start), Some(end)] = nodes.map(position) else {
        return Err("Snap to an existing node.");
    };
    let local_axes = orient_frame(start, end, roll_deg)?;
    Ok(Frame { label, nodes, roll_deg, local_axes })
}

/// Combine explicit frame edits with axes affected by node movement.
pub(crate) fn plan_frame_geometry_changes(
    nodes: &EntityStore<NodeId, Node>,
    frames: &EntityStore<FrameId, Frame>,
    selected: &[FrameId],
    patch: &PropertyPatch,
    positions: &EntityStore<NodeId, [f64; 3]>,
    moved: Changes<FrameId, Frame>,
    mut capture: impl FnMut(FrameId, &Frame, Frame),
) -> Result<(), &'static str> {
    let edited = if patch.label.is_some() || patch.frame_axes.is_some() {
        selected
    } else {
        &[]
    };
    let (invert, roll) = patch.frame_axes.unwrap_or_default();
    for &id in edited {
        let old = frames.get(id).ok_or("Select an existing frame.")?;
        let label = match &patch.label {
            Some(value) => form_validate::frame::validate_label(id, value, frames)?,
            None => old.label.clone(),
        };
        let [a, b] = old.nodes;
        let ends = if invert { [b, a] } else { [a, b] };
        let resolve = |node_id| {
            positions
                .get(node_id)
                .copied()
                .or_else(|| nodes.get(node_id).map(|n| n.position))
        };
        let updated = frame(label, ends, roll.unwrap_or(old.roll_deg), resolve)?;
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
            let old = frames.get(id).ok_or("Select an existing frame.")?;
            let updated = delete::validate_frame_retained(updated)?;
            capture(id, old, updated);
        }
    }
    Ok(())
}

/// Computes frame axes from endpoint order and roll.
pub(crate) fn orient_frame(start: [f64; 3], end: [f64; 3], roll: f64) -> Result<Axes, &'static str> {
    if !roll.is_finite() {
        return Err("Enter a finite frame roll angle.");
    }
    // Local axis 1 follows connectivity, 2 is horizontal and 3 points upward.
    // For vertical members choose global Y as the transverse reference.
    let [dx, dy, dz] = std::array::from_fn(|i| end[i] - start[i]);
    let horizontal = dx.hypot(dy);
    let length = horizontal.hypot(dz);
    if length == 0.0 || !length.is_finite() {
        return Err("Choose a different end position.");
    }
    let axis1 = [dx / length, dy / length, dz / length];
    let axis2 = if horizontal == 0.0 {
        GLOBAL_AXES[1]
    } else {
        [-dy / horizontal, dx / horizontal, 0.0]
    };
    let axis3 = [-axis1[2] * axis2[1], axis1[2] * axis2[0], horizontal / length];
    let basis = if roll == 0.0 {
        [axis1, axis2, axis3]
    } else {
        let (s, c) = roll.to_radians().sin_cos();
        let rotated2 = std::array::from_fn(|i| c * axis2[i] + s * axis3[i]);
        let rotated3 = std::array::from_fn(|i| -s * axis2[i] + c * axis3[i]);
        [axis1, rotated2, rotated3]
    };
    crate::eng::fem_solver::api::validate::frame(start, end, basis)
        .ok_or("Choose a different end position.")
}

/// Computes the midpoint of a frame's endpoints.
pub(crate) fn frame_midpoint(frame: &Frame, nodes: &EntityStore<NodeId, Node>) -> Option<[f64; 3]> {
    let a = nodes.get(frame.nodes[0])?.position;
    let b = nodes.get(frame.nodes[1])?.position;
    Some(std::array::from_fn(|i| (a[i] + b[i]) * 0.5))
}

/// Vertex buffer and per-section index ranges for extruded frame sections.
pub(crate) type SectionExtrusionMesh = (Vec<[f32; 6]>, Vec<(FrameSectionId, std::ops::Range<u32>)>);

/// Builds local-space extrusion template vertices and section vertex ranges.
pub(crate) fn build_section_extrusion_mesh(
    sections: &EntityStore<FrameSectionId, FrameSection>,
) -> SectionExtrusionMesh {
    let mut vertices: Vec<[f32; 6]> = Vec::new();
    let mut ranges = Vec::new();

    for section in sections.values() {
        let polygon = section.geometry.polygon();
        let mesh = section.geometry.mesh();
        let [c2, c3] = section.geometry.properties().centroid;
        let start = vertices.len() as u32;

        let mut emit_ring = |ring: &[[f64; 2]], expect_ccw: bool| {
            if ring.len() < 3 {
                return;
            }
            let is_ccw = signed_area(ring) >= 0.0;
            let n = ring.len();
            for i in 0..n {
                let (p0, p1) = if is_ccw == expect_ccw {
                    (ring[i], ring[(i + 1) % n])
                } else {
                    (ring[(i + 1) % n], ring[i])
                };
                let du = p1[0] - p0[0];
                let dv = p1[1] - p0[1];
                let len = du.hypot(dv);
                if len == 0.0 {
                    continue;
                }
                let n2 = (dv / len) as f32;
                let n3 = (-du / len) as f32;
                let u0 = (p0[0] - c2) as f32;
                let v0 = (p0[1] - c3) as f32;
                let u1 = (p1[0] - c2) as f32;
                let v1 = (p1[1] - c3) as f32;
                vertices.push([0.0, u0, v0, 0.0, n2, n3]);
                vertices.push([0.0, u1, v1, 0.0, n2, n3]);
                vertices.push([1.0, u1, v1, 0.0, n2, n3]);
                vertices.push([0.0, u0, v0, 0.0, n2, n3]);
                vertices.push([1.0, u1, v1, 0.0, n2, n3]);
                vertices.push([1.0, u0, v0, 0.0, n2, n3]);
            }
        };

        emit_ring(&polygon.outer, true);
        for hole in &polygon.holes {
            emit_ring(hole, false);
        }

        let mut emit_cap_tri = |p0: [f64; 2], mut p1: [f64; 2], mut p2: [f64; 2]| {
            if (p1[0] - p0[0]) * (p2[1] - p0[1]) - (p1[1] - p0[1]) * (p2[0] - p0[0]) < 0.0 {
                std::mem::swap(&mut p1, &mut p2);
            }
            let u0 = (p0[0] - c2) as f32;
            let v0 = (p0[1] - c3) as f32;
            let u1 = (p1[0] - c2) as f32;
            let v1 = (p1[1] - c3) as f32;
            let u2 = (p2[0] - c2) as f32;
            let v2 = (p2[1] - c3) as f32;
            vertices.push([1.0, u0, v0, 1.0, 0.0, 0.0]);
            vertices.push([1.0, u1, v1, 1.0, 0.0, 0.0]);
            vertices.push([1.0, u2, v2, 1.0, 0.0, 0.0]);
            vertices.push([0.0, u0, v0, -1.0, 0.0, 0.0]);
            vertices.push([0.0, u2, v2, -1.0, 0.0, 0.0]);
            vertices.push([0.0, u1, v1, -1.0, 0.0, 0.0]);
        };

        if polygon.holes.is_empty() && is_convex(&polygon.outer) {
            let outer = &polygon.outer;
            let p0 = outer[0];
            for i in 1..outer.len().saturating_sub(1) {
                emit_cap_tri(p0, outer[i], outer[i + 1]);
            }
        } else {
            for &[i0, i1, i2] in &mesh.triangles {
                emit_cap_tri(
                    mesh.vertices[i0],
                    mesh.vertices[i1],
                    mesh.vertices[i2],
                );
            }
        }

        let end = vertices.len() as u32;
        if end > start {
            ranges.push((section.id, start..end));
        }
    }

    (vertices, ranges)
}

/// Computes the signed area of a 2D polygon ring.
fn signed_area(ring: &[[f64; 2]]) -> f64 {
    let n = ring.len();
    (0..n)
        .map(|i| {
            let p0 = ring[i];
            let p1 = ring[(i + 1) % n];
            p0[0] * p1[1] - p1[0] * p0[1]
        })
        .sum::<f64>()
        * 0.5
}

/// Returns whether a 2D polygon ring is strictly convex.
fn is_convex(ring: &[[f64; 2]]) -> bool {
    let n = ring.len();
    if n < 3 {
        return false;
    }
    let mut sign = 0.0_f64;
    for i in 0..n {
        let a = ring[i];
        let b = ring[(i + 1) % n];
        let c = ring[(i + 2) % n];
        let cross = (b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0]);
        if cross != 0.0 {
            if sign == 0.0 {
                sign = cross;
            } else if sign * cross < 0.0 {
                return false;
            }
        }
    }
    sign != 0.0
}
