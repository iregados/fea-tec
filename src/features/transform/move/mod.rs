pub(super) mod view;

use std::collections::{BTreeMap, BTreeSet, HashSet};

use super::domain::{TransformPlan, TranslationInput};
use super::domain::spatial::{SpatialIndex, ordered};
use crate::models::geometry::{Frame, MergedMove, Node, Positions, Shell, ShellContext, frame_local_axes};

pub(super) fn plan(
    input: &TranslationInput<'_>,
    ids: &BTreeSet<usize>,
) -> Result<TransformPlan, &'static str> {
    let TranslationInput { nodes, frames, shells, shells_ctx, .. } = *input;
    let mut stationary = SpatialIndex::new();
    for (i, n) in nodes.iter().enumerate() {
        if !ids.contains(&i) {
            stationary.insert(i, n.position);
        }
    }
    let mut before = Positions::new();
    let mut after = Positions::new();
    let mut merges = BTreeMap::new();
    for &i in ids {
        let dest = input.destination(i, 1)?;
        if let Some(target) = stationary.find(dest) {
            merges.insert(i, target);
        } else {
            before.insert(i, nodes[i].position);
            after.insert(i, dest);
        }
    }
    if merges.is_empty() {
        Ok(TransformPlan::Move { before, after })
    } else {
        Ok(TransformPlan::MoveMerge(plan_move_merge(
            nodes, frames, shells, before, after, &merges, shells_ctx,
        )?))
    }
}

fn plan_move_merge(
    nodes: &[Node],
    frames: &[Frame],
    shells: &[Shell],
    before_positions: Positions,
    after_positions: Positions,
    merges: &BTreeMap<usize, usize>,
    shells_ctx: &ShellContext<'_>,
) -> Result<MergedMove, &'static str> {
    let node_indices: Vec<usize> = merges.keys().copied().collect();
    let resolve = |j: usize| merges.get(&j).copied().unwrap_or(j);
    let is_affected = |j: usize| merges.contains_key(&j) || after_positions.contains_key(&j);
    let final_pos = |j: usize| {
        let r = resolve(j);
        after_positions.get(&r).copied().unwrap_or(nodes[r].position)
    };

    let mut moved_edges = HashSet::new();
    let mut before_frames = Vec::new();
    let mut after_frames = Vec::new();
    for (i, frame) in frames.iter().enumerate() {
        let [ra, rb] = frame.nodes.map(resolve);
        if ra == rb {
            return Err("Moving these nodes would collapse a connected frame.");
        }
        if frame.nodes.iter().any(|&j| is_affected(j)) {
            if !moved_edges.insert(ordered([ra, rb])) {
                return Err("Two moving frames would connect the same nodes.");
            }
            let axes = frame_local_axes(final_pos(ra), final_pos(rb), frame.roll_deg)
                .ok_or("Choose a different end position.")?;
            before_frames.push((i, frame.nodes, frame.local_axes));
            after_frames.push((i, [ra, rb], axes));
        }
    }

    let frame_indices = frames.iter().enumerate()
        .filter(|(_, frame)| !frame.nodes.iter().any(|&j| is_affected(j))
            && moved_edges.contains(&ordered(frame.nodes)))
        .map(|(i, _)| i)
        .collect();

    let mut moved_shells = HashSet::new();
    let mut before_shells = Vec::new();
    let mut after_shells = Vec::new();
    for (i, shell) in shells.iter().enumerate() {
        let remapped = shell.nodes.map(resolve);
        if remapped.has_duplicates() {
            return Err("Moving these nodes would collapse a connected shell.");
        }
        if shell.nodes.indices().iter().any(|&j| is_affected(j)) {
            if !moved_shells.insert(remapped.sorted()) {
                return Err("Two moving shells would connect the same nodes.");
            }
            let mut proposed = shell.clone();
            proposed.nodes = remapped;
            proposed.set_axes(None, nodes, &after_positions)?;
            proposed.validate(
                shells_ctx.properties.get(&i),
                nodes,
                shells_ctx.materials,
                shells_ctx.sections,
                &after_positions,
            )?;
            before_shells.push((i, shell.nodes, shell.local_axes));
            after_shells.push((i, proposed.nodes, proposed.local_axes));
        }
    }

    let shell_indices = shells.iter().enumerate()
        .filter(|(_, shell)| !shell.nodes.indices().iter().any(|&j| is_affected(j))
            && moved_shells.contains(&shell.nodes.sorted()))
        .map(|(i, _)| i)
        .collect();

    Ok(MergedMove {
        node_indices,
        frame_indices,
        shell_indices,
        before_positions,
        after_positions,
        before_frames,
        after_frames,
        before_shells,
        after_shells,
    })
}
