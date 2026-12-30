use std::collections::{BTreeMap, HashSet};

use crate::core::data::project::{FrameJson, NodeJson, ShellJson};
use crate::models::{
    geometry::{Frame, Node, Shell, ShellNodes, frame_local_axes, node_local_axes},
    material::Material,
    shell_property::ShellProperty,
    shell_section::ShellSectionLibrary,
};

pub(super) fn nodes(raw: Vec<NodeJson>) -> Result<Vec<Node>, String> {
    raw
        .into_iter()
        .enumerate()
        .map(|(i, NodeJson { label, position, local_angles_deg: angles })| {
            if !position.iter().all(|&v| (v as f32).is_finite()) {
                return Err(format!("Node {i} has non-finite or out-of-range coordinates."));
            }
            if !angles.iter().all(|v| v.is_finite()) {
                return Err(format!("Node {i} has non-finite local axis angles."));
            }
            Ok(Node {
                label,
                position,
                local_axes: node_local_axes(angles),
                local_angles_deg: angles,
            })
        })
        .collect()
}

pub(super) fn frames(raw: Vec<FrameJson>, nodes: &[Node]) -> Result<Vec<Frame>, String> {
    raw
        .into_iter()
        .enumerate()
        .map(|(i, frame)| {
            let [a, b] = frame.nodes;
            if a >= nodes.len() || b >= nodes.len() || a == b {
                return Err(format!("Frame {i} references invalid node indices."));
            }
            if !frame.roll_deg.is_finite() {
                return Err(format!("Frame {i} has a non-finite roll angle."));
            }
            let local_axes = frame_local_axes(nodes[a].position, nodes[b].position, frame.roll_deg)
                .ok_or_else(|| format!("Frame {i} has zero or degenerate length."))?;
            Ok(Frame {
                label: frame.label,
                nodes: frame.nodes,
                local_axes,
                roll_deg: frame.roll_deg,
            })
        })
        .collect()
}

pub(super) fn shells(
    raw: Vec<ShellJson>,
    shell_properties: &BTreeMap<usize, ShellProperty>,
    nodes: &[Node],
    materials: &[Material],
    shell_sections: &ShellSectionLibrary,
) -> Result<Vec<Shell>, String> {
    let mut labels = HashSet::new();
    let mut faces = HashSet::new();
    let mut shells = Vec::with_capacity(raw.len());
    for (i, shell) in raw.into_iter().enumerate() {
        let corners = match *shell.nodes.as_slice() {
            [a, b, c] => ShellNodes::Triangle([a, b, c]),
            [a, b, c, d] => ShellNodes::Quad([a, b, c, d]),
            _ => return Err(format!("Shell {i} needs three or four nodes.")),
        };
        if !labels.insert(shell.label.clone()) || !faces.insert(corners.sorted()) {
            return Err(format!("Shell {i} repeats a label or face."));
        }
        shells.push(Shell::new(
            shell.label, corners, shell.angle_deg, shell_properties.get(&i),
            nodes, materials, shell_sections,
        ).map_err(|error| format!("Shell {i}: {error}"))?);
    }
    Ok(shells)
}
