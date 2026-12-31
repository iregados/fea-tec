use std::collections::{BTreeMap, BTreeSet, HashSet};

use super::TranslationPlan;
use super::util::{TranslationInput, map_corners, spatial};
use crate::core::domain::geometry;
use crate::core::domain::operation_validate::copy;
use crate::core::domain::validation::frame::ordered;
use crate::models::geometry::NodeId;

/// Plans translated copies of the selected geometry.
pub(super) fn plan(
    input: &TranslationInput<'_>,
    ids: &BTreeSet<NodeId>,
    count: u32,
) -> Result<TranslationPlan, &'static str> {
    let TranslationInput {
        nodes, frames, shells, selected_frames, selected_shells, ..
    } = *input;
    let mut index = spatial::from_nodes(nodes.iter());
    let mut edges = HashSet::new();
    if !selected_frames.is_empty() {
        edges.extend(frames.values().map(|f| ordered(f.nodes)));
    }
    let mut shell_keys = HashSet::new();
    if !selected_shells.is_empty() {
        shell_keys.extend(shells.values().map(|s| geometry::shell::shell_key(s.nodes)));
    }
    let mut node_labels = geometry::node::unused_labels(nodes);
    let mut frame_labels = geometry::frame::unused_labels(frames);
    let mut shell_labels = geometry::shell::unused_labels(shells);
    let mut next_nodes = nodes.clone();
    let mut next_frames = frames.clone();
    let mut next_shells = shells.clone();
    let mut added_nodes = Vec::new();
    let mut added_frames = Vec::new();
    let mut added_shells = Vec::new();
    let mut targets = BTreeMap::new();

    for step in 1..=count {
        for &i in ids {
            let position = input.destination(i, step)?;
            let target = if let Some(existing) = spatial::find(&index, position) {
                existing
            } else {
                let src = nodes.get(i).ok_or("Select an existing node.")?;
                let node = geometry::node(
                    node_labels.next().expect("infinite label sequence"),
                    position,
                    src.local_angles_deg,
                )?;
                let id = next_nodes.insert(node.clone());
                added_nodes.push((i, id, node));
                spatial::insert(&mut index, id, position);
                id
            };
            targets.insert(i, target);
        }
        for &i in selected_frames {
            let frame = frames.get(i).ok_or("Select an existing frame.")?;
            let pair = frame.nodes.map(|j| targets[&j]);
            copy::validate_frame(pair, &mut edges)?;
            let added = geometry::frame(
                frame_labels.next().expect("infinite label sequence"),
                pair,
                frame.roll_deg,
                |id| next_nodes.get(id).map(|node| node.position),
            ).map_err(|_| "The copy would create a zero-length frame.")?;
            let id = next_frames.insert(added.clone());
            added_frames.push((i, id, added));
        }
        for &i in selected_shells {
            let shell = shells.get(i).ok_or("Select an existing shell.")?;
            let corners = map_corners(shell.nodes, |j| targets[&j]);
            copy::validate_shell(corners, &mut shell_keys)?;
            let copied = geometry::shell(
                shell_labels.next().expect("infinite label sequence"),
                corners,
                shell.angle_deg,
                |id| next_nodes.get(id).map(|node| node.position),
            )?;
            let id = next_shells.insert(copied.clone());
            added_shells.push((i, id, copied));
        }
    }
    copy::validate_additions(added_nodes.len(), added_frames.len(), added_shells.len())?;
    Ok(TranslationPlan::Copy {
        nodes: added_nodes,
        frames: added_frames,
        shells: added_shells,
    })
}
