pub(super) mod view;

use std::collections::{BTreeMap, BTreeSet, HashSet};

use super::domain::{TransformPlan, TranslationInput};
use super::domain::spatial::{SpatialIndex, labels, ordered};
use super::Translation;
use crate::models::geometry::{Copies, Frame, Node, Shell, ShellNodes, frame_local_axes};

pub(super) fn parse_count(count: &str) -> Result<Translation, &'static str> {
    count.trim().parse::<u32>().ok()
        .filter(|n| (1..=1000).contains(n))
        .map(Translation::Copy)
        .ok_or("Enter a copy count from 1 to 1000.")
}

pub(super) fn plan(
    input: &TranslationInput<'_>,
    ids: &BTreeSet<usize>,
    count: u32,
) -> Result<TransformPlan, &'static str> {
    let TranslationInput {
        nodes, frames, shells, selected_frames, selected_shells, shells_ctx, ..
    } = *input;
    let mut spatial = SpatialIndex::new();
    for (i, n) in nodes.iter().enumerate() {
        spatial.insert(i, n.position);
    }
    let mut edges = HashSet::new();
    if !selected_frames.is_empty() {
        edges.extend(frames.iter().map(|f| ordered(f.nodes)));
    }
    let mut shell_keys = HashSet::new();
    if !selected_shells.is_empty() {
        shell_keys.extend(shells.iter().map(|s| s.nodes.sorted()));
    }
    let mut node_labels = labels(nodes.iter().map(|n| n.label.as_str()));
    let mut frame_labels = labels(frames.iter().map(|f| f.label.as_str()));
    let mut shell_labels = labels(shells.iter().map(|s| s.label.as_str()));
    let mut added_nodes = Vec::new();
    let mut added_frames = Vec::new();
    let mut added_shells = Vec::new();
    let mut copies = Copies::default();
    let mut targets = BTreeMap::new();

    for step in 1..=count {
        for &i in ids {
            let position = input.destination(i, step)?;
            let target = if let Some(existing) = spatial.find(position) {
                existing
            } else {
                let index = nodes.len() + added_nodes.len();
                copies.nodes.push((i, index));
                added_nodes.push(Node {
                    position,
                    label: node_labels.next().expect("infinite label sequence"),
                    local_axes: nodes[i].local_axes,
                    local_angles_deg: nodes[i].local_angles_deg,
                });
                spatial.insert(index, position);
                index
            };
            targets.insert(i, target);
        }
        let resolved_pos = |idx: usize| {
            if idx < nodes.len() {
                nodes[idx].position
            } else {
                added_nodes[idx - nodes.len()].position
            }
        };
        for &i in selected_frames {
            let frame = &frames[i];
            let pair = frame.nodes.map(|j| targets[&j]);
            if pair[0] == pair[1] {
                return Err("The copy would create a zero-length frame.");
            }
            if !edges.insert(ordered(pair)) {
                return Err("A frame already connects these nodes.");
            }
            let local_axes = frame_local_axes(resolved_pos(pair[0]), resolved_pos(pair[1]), frame.roll_deg)
                .ok_or("The copy would create a zero-length frame.")?;
            copies.frames.push((i, frames.len() + added_frames.len()));
            added_frames.push(Frame {
                label: frame_labels.next().expect("infinite label sequence"),
                nodes: pair,
                local_axes,
                roll_deg: frame.roll_deg,
            });
        }
        for &i in selected_shells {
            let shell = &shells[i];
            let corners = shell.nodes.map(|j| targets[&j]);
            if corners.has_duplicates() {
                return Err("The copy would create a degenerate shell.");
            }
            if !shell_keys.insert(corners.sorted()) {
                return Err("A shell already connects these nodes.");
            }
            let probe_nodes: Vec<_> = corners
                .indices()
                .iter()
                .map(|&id| Node::new(resolved_pos(id), String::new()))
                .collect();
            let probe_corners = match corners {
                ShellNodes::Triangle(_) => ShellNodes::Triangle([0, 1, 2]),
                ShellNodes::Quad(_) => ShellNodes::Quad([0, 1, 2, 3]),
            };
            let mut copied = Shell::new(
                shell_labels.next().expect("infinite label sequence"),
                probe_corners,
                shell.angle_deg,
                shells_ctx.properties.get(&i),
                &probe_nodes,
                shells_ctx.materials,
                shells_ctx.sections,
            )?;
            copied.nodes = copied.nodes.map(|local| corners.indices()[local]);
            copies.shells.push((i, shells.len() + added_shells.len()));
            added_shells.push(copied);
        }
    }
    if added_nodes.is_empty() && added_frames.is_empty() && added_shells.is_empty() {
        return Err("Objects already exist at all destinations.");
    }
    Ok(TransformPlan::Copy {
        nodes: added_nodes,
        frames: added_frames,
        shells: added_shells,
        copies,
    })
}
