use std::collections::HashSet;

use crate::core::data::project::{FrameJson, NodeJson, ShellJson};
use crate::core::domain::{file::validate, geometry};
use crate::models::{
    FrameId, NodeId, ShellId,
    geometry::{Frame, Node, Shell},
    utils::EntityStore,
};

pub(super) fn nodes(raw: Vec<NodeJson>) -> Result<EntityStore<NodeId, Node>, String> {
    let mut positions = HashSet::with_capacity(raw.len());
    let entries = raw
        .into_iter()
        .map(|NodeJson { id, label, position, local_angles_deg: angles }| {
            let id = NodeId(id);
            validate::node_position(id, position, &mut positions)?;
            let node = geometry::node(label, position, angles)
                .map_err(|error| format!("Node {}: {error}", id.0))?;
            Ok((id, node))
        })
        .collect::<Result<Vec<_>, String>>()?;
    EntityStore::try_from_entries(entries)
}

pub(super) fn frames(
    raw: Vec<FrameJson>,
    nodes: &EntityStore<NodeId, Node>,
) -> Result<EntityStore<FrameId, Frame>, String> {
    let mut edges = HashSet::with_capacity(raw.len());
    let entries = raw
        .into_iter()
        .map(|frame| {
            let id = FrameId(frame.id);
            let ends = frame.nodes.map(NodeId);
            validate::frame_ends(id, ends, &mut edges)?;
            let frame = geometry::frame(
                frame.label,
                ends,
                frame.roll_deg,
                |id| nodes.get(id).map(|node| node.position),
            ).map_err(|error| format!("Frame {}: {error}", id.0))?;
            Ok((id, frame))
        })
        .collect::<Result<Vec<_>, String>>()?;
    EntityStore::try_from_entries(entries)
}

pub(super) fn shells(
    raw: Vec<ShellJson>,
    nodes: &EntityStore<NodeId, Node>,
) -> Result<EntityStore<ShellId, Shell>, String> {
    let mut labels = HashSet::with_capacity(raw.len());
    let mut faces = HashSet::with_capacity(raw.len());
    let mut shells = Vec::with_capacity(raw.len());
    for shell in raw {
        let id = ShellId(shell.id);
        let corners = validate::shell_corners(
            id, &shell.label, &shell.nodes, &mut labels, &mut faces,
        )?;
        let built = geometry::shell(shell.label, corners, shell.angle_deg, |id| {
            nodes.get(id).map(|node| node.position)
        }).map_err(|error| format!("Shell {}: {error}", shell.id))?;
        shells.push((id, built));
    }
    EntityStore::try_from_entries(shells)
}
