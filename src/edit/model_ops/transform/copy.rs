use crate::edit::{History, Target};
use crate::models::edits::PropertyDelta;
use crate::models::geometry::{Frame, FrameId, Node, NodeId, Shell, ShellId};

/// Insert copied geometry and its assignments together.
pub(super) fn commit_copy(
    model: &mut Target<'_>,
    history: &mut History,
    nodes: Vec<(NodeId, NodeId, Node)>,
    frames: Vec<(FrameId, FrameId, Frame)>,
    shells: Vec<(ShellId, ShellId, Shell)>,
) {
    let mut next = PropertyDelta::default();
    capture_assignments(
        model,
        &mut next,
        nodes.iter().map(|&(src, id, _)| (src, id)),
        frames.iter().map(|&(src, id, _)| (src, id)),
        shells.iter().map(|&(src, id, _)| (src, id)),
    );
    next.nodes = nodes.into_iter().map(|(_, id, n)| (id, Some(n))).collect();
    next.frames = frames.into_iter().map(|(_, id, f)| (id, Some(f))).collect();
    next.shells = shells.into_iter().map(|(_, id, s)| (id, Some(s))).collect();
    super::changes::commit_geometry(model, history, next.removals(), next);
}

/// Read assignments at source IDs and record them at their destination IDs.
pub(super) fn capture_assignments(
    model: &Target<'_>,
    delta: &mut PropertyDelta,
    nodes: impl Iterator<Item = (NodeId, NodeId)> + Clone,
    frames: impl Iterator<Item = (FrameId, FrameId)> + Clone,
    shells: impl Iterator<Item = (ShellId, ShellId)> + Clone,
) {
    let restraints = &model.assignments.restraints;
    let fp = &model.assignments.frame_assignments;
    let sp = &model.assignments.shell_assignments;
    for (src, id) in nodes.clone() {
        if let Some(&value) = restraints.get(src) {
            delta.restraints.push((id, Some(value)));
        }
    }
    for (src, id) in frames.clone() {
        if let Some(value) = fp.get(src) {
            delta.frame_properties.push((id, Some(value.clone())));
        }
    }
    for (src, id) in shells.clone() {
        if let Some(value) = sp.get(src) {
            delta.shell_properties.push((id, Some(value.clone())));
        }
    }
    for (case_id, case) in model.assignments.loads.iter() {
        for (src, id) in nodes.clone() {
            if let Some(&load) = case.node_loads.get(src) {
                delta.node_loads.push((case_id, id, Some(load)));
            }
        }
        for (src, id) in frames.clone() {
            if let Some(&load) = case.frame_loads.get(src) {
                delta.frame_loads.push((case_id, id, Some(load)));
            }
        }
        for (src, id) in shells.clone() {
            if let Some(&load) = case.shell_loads.get(src) {
                delta.shell_loads.push((case_id, id, Some(load)));
            }
        }
    }
}
