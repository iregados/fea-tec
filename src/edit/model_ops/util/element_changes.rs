use std::sync::Arc;

use crate::core::domain::transform;
use crate::edit::{History, Target, history::Entry};
use crate::models::edits::ActionDelta;
use crate::models::geometry::{FrameId, NodeId, ShellId};
use crate::models::utils::{EntityId, EntityStore};

/// The opposite side of an insertion or removal has the same IDs and no values.
pub(in super::super) fn removal_values(values: &ActionDelta) -> ActionDelta {
    ActionDelta {
        nodes: values.nodes.iter().map(|&(id, _)| (id, None)).collect(),
        frames: values.frames.iter().map(|&(id, _)| (id, None)).collect(),
        shells: values.shells.iter().map(|&(id, _)| (id, None)).collect(),
        frame_properties: values.frame_properties.iter().map(|&(id, _)| (id, None)).collect(),
        shell_properties: values.shell_properties.iter().map(|&(id, _)| (id, None)).collect(),
        restraints: values.restraints.iter().map(|&(id, _)| (id, None)).collect(),
        node_loads: values.node_loads.iter().map(|&(c, id, _)| (c, id, None)).collect(),
        frame_loads: values.frame_loads.iter().map(|&(c, id, _)| (c, id, None)).collect(),
        shell_loads: values.shell_loads.iter().map(|&(c, id, _)| (c, id, None)).collect(),
    }
}

/// Capture selected geometry and assignments before deletion or a merge.
pub(in super::super) fn capture_removal(
    model: &Target<'_>,
    nodes: &[NodeId],
    frames: &[FrameId],
    shells: &[ShellId],
) -> ActionDelta {
    let geometry = &model.geometry;
    let mut prev = ActionDelta {
        nodes: existing(&geometry.nodes, nodes),
        frames: existing(&geometry.frames, frames),
        shells: existing(&geometry.shells, shells),
        ..Default::default()
    };
    transform::capture_assignments(
        model.assignments,
        &mut prev,
        nodes.iter().map(|&id| (id, id)),
        frames.iter().map(|&id| (id, id)),
        shells.iter().map(|&id| (id, id)),
    );
    prev
}

/// Collect stored values for the requested IDs.
fn existing<I: EntityId, T: Clone>(items: &EntityStore<I, T>, ids: &[I]) -> Vec<(I, Option<T>)> {
    ids.iter().filter_map(|&id| Some((id, Some(items.get(id)?.clone())))).collect()
}

/// Apply an element edit and record both sides for undo and redo.
pub(in super::super) fn commit_element_changes(
    model: &mut Target<'_>,
    history: &mut History,
    prev: ActionDelta,
    next: ActionDelta,
) {
    apply_element_changes(model, &next);
    history.record(Entry::from_pair(prev, next, apply_element_changes));
}

/// Restore geometry, assignments, restraints and loads from stored values.
fn apply_element_changes(model: &mut Target<'_>, delta: &ActionDelta) {
    apply_store_changes(&mut model.geometry.nodes, &delta.nodes);
    apply_store_changes(&mut model.geometry.frames, &delta.frames);
    apply_store_changes(&mut model.geometry.shells, &delta.shells);
    apply_store_changes(&mut model.assignments.frame_assignments, &delta.frame_properties);
    apply_store_changes(&mut model.assignments.shell_assignments, &delta.shell_properties);
    apply_store_changes(&mut model.assignments.restraints, &delta.restraints);
    apply_load_changes(model, delta);
}

/// Avoid cloning a shared store when the edit leaves it unchanged.
fn apply_store_changes<Id: EntityId, T: Clone>(
    store: &mut Arc<EntityStore<Id, T>>,
    changes: &[(Id, Option<T>)],
) {
    if !changes.is_empty() {
        Arc::make_mut(store).apply_changes(changes);
    }
}

/// Write stored load values for Save, undo and redo.
fn apply_load_changes(model: &mut Target<'_>, delta: &ActionDelta) {
    if delta.node_loads.is_empty() && delta.frame_loads.is_empty() && delta.shell_loads.is_empty() {
        return;
    }
    let cases = Arc::make_mut(&mut model.assignments.loads);
    for &(case_id, id, value) in &delta.node_loads {
        if let Some(case) = cases.get_mut(case_id) {
            Arc::make_mut(&mut case.node_loads).set(id, value);
        }
    }
    for &(case_id, id, value) in &delta.frame_loads {
        if let Some(case) = cases.get_mut(case_id) {
            Arc::make_mut(&mut case.frame_loads).set(id, value);
        }
    }
    for &(case_id, id, value) in &delta.shell_loads {
        if let Some(case) = cases.get_mut(case_id) {
            Arc::make_mut(&mut case.shell_loads).set(id, value);
        }
    }
}
