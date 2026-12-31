use crate::edit::{History, Target};
use crate::edit::model_ops::properties::apply_property_delta;
use crate::models::edits::PropertyDelta;
use crate::edit::history::Entry;
use crate::core::domain::operation_validate::delete::removable_nodes;
use crate::core::domain::transform::{self, Translation, TranslationPlan};
use crate::models::state::SelectionState;
use crate::models::geometry::{FrameId, NodeId, ShellId};
use crate::models::utils::{EntityId, EntityStore};

/// Deletes selected geometry and records its assignments in the same undo step.
pub(crate) fn delete_selection(
    model: &mut Target<'_>,
    history: &mut History,
    nodes: &[NodeId],
    frames: &[FrameId],
    shells: &[ShellId],
) -> Option<Vec<NodeId>> {
    let nodes = removable_nodes(nodes, &model.geometry.frames, &model.geometry.shells, frames, shells);
    let prev = capture_removal(model, &nodes, frames, shells);
    if prev.nodes.is_empty() && prev.frames.is_empty() && prev.shells.is_empty() {
        return None;
    }
    let next = prev.removals();
    commit_geometry(model, history, prev, next);
    Some(nodes)
}

/// Apply a geometry edit and record both sides for undo and redo.
pub(super) fn commit_geometry(
    model: &mut Target<'_>,
    history: &mut History,
    prev: PropertyDelta,
    next: PropertyDelta,
) {
    apply_property_delta(model, &next);
    history.record(Entry::from_pair(prev, next, apply_property_delta));
}

/// Capture selected geometry and assignments before deletion.
pub(super) fn capture_removal(
    model: &Target<'_>,
    nodes: &[NodeId],
    frames: &[FrameId],
    shells: &[ShellId],
) -> PropertyDelta {
    let geometry = &model.geometry;
    let mut prev = PropertyDelta {
        nodes: existing(&geometry.nodes, nodes),
        frames: existing(&geometry.frames, frames),
        shells: existing(&geometry.shells, shells),
        ..Default::default()
    };
    super::copy::capture_assignments(
        model,
        &mut prev,
        nodes.iter().map(|&id| (id, id)),
        frames.iter().map(|&id| (id, id)),
        shells.iter().map(|&id| (id, id)),
    );
    prev
}

/// Plans a translation and commits the resulting move, merge, or copy.
pub(crate) fn apply_transform(
    model: &mut Target<'_>,
    history: &mut History,
    selection: &SelectionState,
    action: Translation,
    delta: [f64; 3],
) -> Result<Option<Vec<NodeId>>, &'static str> {
    let plan = transform::plan_translation(model.geometry, selection, action, delta)?;
    match plan {
        TranslationPlan::Move(positions) => super::r#move::commit_move(model, history, positions)?,
        TranslationPlan::MoveMerge { nodes, frames, shells, patch } => {
            super::merge::commit_move_merge(model, history, &nodes, &frames, &shells, patch)?;
            return Ok(Some(nodes));
        }
        TranslationPlan::Copy { nodes, frames, shells } => {
            super::copy::commit_copy(model, history, nodes, frames, shells);
        }
    }
    Ok(None)
}

/// Collect stored values for the requested IDs.
fn existing<I: EntityId, T: Clone>(items: &EntityStore<I, T>, ids: &[I]) -> Vec<(I, Option<T>)> {
    ids.iter().filter_map(|&id| Some((id, Some(items.get(id)?.clone())))).collect()
}

impl PropertyDelta {
    /// The opposite side of an insertion or removal has the same IDs and no values.
    pub(super) fn removals(&self) -> Self {
        Self {
            nodes: self.nodes.iter().map(|&(id, _)| (id, None)).collect(),
            frames: self.frames.iter().map(|&(id, _)| (id, None)).collect(),
            shells: self.shells.iter().map(|&(id, _)| (id, None)).collect(),
            frame_properties: self.frame_properties.iter().map(|&(id, _)| (id, None)).collect(),
            shell_properties: self.shell_properties.iter().map(|&(id, _)| (id, None)).collect(),
            restraints: self.restraints.iter().map(|&(id, _)| (id, None)).collect(),
            node_loads: self.node_loads.iter().map(|&(c, id, _)| (c, id, None)).collect(),
            frame_loads: self.frame_loads.iter().map(|&(c, id, _)| (c, id, None)).collect(),
            shell_loads: self.shell_loads.iter().map(|&(c, id, _)| (c, id, None)).collect(),
        }
    }
}
