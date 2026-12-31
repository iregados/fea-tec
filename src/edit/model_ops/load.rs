use std::sync::Arc;

use crate::edit::{History, Target};
use crate::models::edits::PropertyDelta;
use crate::models::properties::PropertyPatch;
use crate::edit::history::Entry;
use crate::core::domain::load;
use crate::models::geometry::{FrameId, NodeId, ShellId};
use crate::models::load::LoadName;

/// Update load cases, keeping deleted cases and their loads for undo.
pub(crate) fn commit_load_names(
    model: &mut Target<'_>,
    history: &mut History,
    names: &[LoadName],
) {
    let mut next = (*model.assignments.loads).clone();
    load::case::apply_names(&mut next, names);
    let (prev_cases, next_cases) = super::store_diff::diff_stores(&model.assignments.loads, &next);
    if next_cases.is_empty() {
        return;
    }
    model.assignments.loads = Arc::new(next);
    history.record(Entry::from_pair(prev_cases, next_cases, |model, cases| {
        Arc::make_mut(&mut model.assignments.loads).apply_changes(cases);
    }));
}

/// Capture the selected load values for one side of a property edit.
pub(super) fn capture_load_patch(
    model: &Target<'_>,
    nodes: &[NodeId],
    frames: &[FrameId],
    shells: &[ShellId],
    patch: &PropertyPatch,
    delta: &mut PropertyDelta,
) {
    let state = &model.assignments.loads;
    for &(case, _) in &patch.node_loads {
        let Some(c) = state.get(case) else { continue };
        for &id in nodes {
            delta.node_loads.push((case, id, c.node_loads.get(id).copied()));
        }
    }
    for &(case, _) in &patch.frame_loads {
        let Some(c) = state.get(case) else { continue };
        for &id in frames {
            delta.frame_loads.push((case, id, c.frame_loads.get(id).copied()));
        }
    }
    for &(case, _) in &patch.shell_loads {
        let Some(c) = state.get(case) else { continue };
        for &id in shells {
            delta.shell_loads.push((case, id, c.shell_loads.get(id).copied()));
        }
    }
}

/// Set or clear loads as part of the same undo step as the other property edits.
pub(super) fn apply_loads(
    model: &mut Target<'_>,
    nodes: &[NodeId],
    frames: &[FrameId],
    shells: &[ShellId],
    patch: &PropertyPatch,
) {
    let cases = Arc::make_mut(&mut model.assignments.loads);
    for &(case, patch) in &patch.node_loads {
        let Some(case) = cases.get_mut(case) else { continue };
        let loads = Arc::make_mut(&mut case.node_loads);
        for &node in nodes {
            let current = loads.get(node).copied().unwrap_or_default();
            loads.set(node, load::node::apply_patch(current, patch));
        }
    }
    for &(case, patch) in &patch.frame_loads {
        let Some(case) = cases.get_mut(case) else { continue };
        let loads = Arc::make_mut(&mut case.frame_loads);
        for &frame in frames {
            let current = loads.get(frame).copied().unwrap_or_default();
            loads.set(frame, load::frame::apply_patch(current, patch));
        }
    }
    for &(case, patch) in &patch.shell_loads {
        let Some(case) = cases.get_mut(case) else { continue };
        let loads = Arc::make_mut(&mut case.shell_loads);
        for &shell in shells {
            let current = loads.get(shell).copied().unwrap_or_default();
            loads.set(shell, load::shell::apply_patch(current, patch));
        }
    }
}
