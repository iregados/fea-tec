use std::collections::{BTreeMap, HashSet};

use super::super::TranslationPlan;
use super::super::util::{TranslationInput, map_corners};
use crate::core::domain::geometry::shell::{corner_ids, shell_key};
use crate::core::domain::geometry::{orient_frame, orient_shell};
use crate::core::domain::operation_validate::{
    validate_move, validate_moved_frame, validate_moved_shell,
};
use crate::core::domain::validation::frame::ordered;
use crate::models::edits::GeometryPatch;
use crate::models::geometry::NodeId;
use crate::models::utils::EntityStore;

/// Plans connectivity changes for nodes merged during a move.
pub(super) fn plan_move_merge(
    input: &TranslationInput<'_>,
    positions: EntityStore<NodeId, [f64; 3]>,
    merges: &BTreeMap<NodeId, NodeId>,
) -> Result<TranslationPlan, &'static str> {
    let TranslationInput { nodes, frames, shells, .. } = *input;
    validate_move(nodes, &positions, Some(merges))?;
    let node_indices: Vec<NodeId> = merges.keys().copied().collect();
    let resolve = |j: NodeId| merges.get(&j).copied().unwrap_or(j);
    let is_affected = |j: NodeId| merges.contains_key(&j) || positions.contains(j);
    let final_pos = |j: NodeId| {
        let r = resolve(j);
        positions.get(r).copied().unwrap_or_else(|| nodes.get(r).expect("valid node id").position)
    };

    let mut moved_edges = HashSet::new();
    let mut moved_frames = Vec::new();
    for (i, frame) in frames.iter() {
        if frame.nodes.iter().any(|&j| is_affected(j)) {
            let [ra, rb] = frame.nodes.map(resolve);
            validate_moved_frame([ra, rb], &mut moved_edges)?;
            let axes = orient_frame(final_pos(ra), final_pos(rb), frame.roll_deg)?;
            moved_frames.push((i, [ra, rb], axes));
        }
    }

    let frame_indices = frames.iter()
        .filter(|(_, frame)| !frame.nodes.iter().any(|&j| is_affected(j))
            && moved_edges.contains(&ordered(frame.nodes)))
        .map(|(i, _)| i)
        .collect();

    let mut moved_shells_set = HashSet::new();
    let mut moved_shells = Vec::new();
    for (i, shell) in shells.iter() {
        if corner_ids(&shell.nodes).iter().any(|&j| is_affected(j)) {
            let remapped = map_corners(shell.nodes, resolve);
            validate_moved_shell(remapped, &mut moved_shells_set)?;
            let (corners, axes) = orient_shell(remapped, shell.angle_deg, |id| {
                positions
                    .get(id)
                    .copied()
                    .or_else(|| nodes.get(id).map(|n| n.position))
            })?;
            moved_shells.push((i, corners, axes));
        }
    }

    let shell_indices = shells.iter()
        .filter(|(_, shell)| !corner_ids(&shell.nodes).iter().any(|&j| is_affected(j))
            && moved_shells_set.contains(&shell_key(shell.nodes)))
        .map(|(id, _)| id)
        .collect();

    Ok(TranslationPlan::MoveMerge {
        nodes: node_indices,
        frames: frame_indices,
        shells: shell_indices,
        patch: GeometryPatch {
            positions,
            frames: moved_frames,
            shells: moved_shells,
        },
    })
}
