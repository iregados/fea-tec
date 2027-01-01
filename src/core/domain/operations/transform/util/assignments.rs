use crate::app::state::AssignmentsState;
use crate::models::edits::ActionDelta;
use crate::models::geometry::{FrameId, NodeId, ShellId};

/// Read assignments at source IDs and record them at their destination IDs.
pub(crate) fn capture_assignments(
    assignments: &AssignmentsState,
    delta: &mut ActionDelta,
    nodes: impl Iterator<Item = (NodeId, NodeId)> + Clone,
    frames: impl Iterator<Item = (FrameId, FrameId)> + Clone,
    shells: impl Iterator<Item = (ShellId, ShellId)> + Clone,
) {
    for (src, id) in nodes.clone() {
        if let Some(&value) = assignments.restraints.get(src) {
            delta.restraints.push((id, Some(value)));
        }
    }
    for (src, id) in frames.clone() {
        if let Some(value) = assignments.frame_assignments.get(src) {
            delta.frame_properties.push((id, Some(value.clone())));
        }
    }
    for (src, id) in shells.clone() {
        if let Some(value) = assignments.shell_assignments.get(src) {
            delta.shell_properties.push((id, Some(value.clone())));
        }
    }
    for (case_id, case) in assignments.loads.iter() {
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
