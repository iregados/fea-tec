use crate::edit::{History, Target, history::Entry};
use super::{node, frame, shell, restraint, load};
use crate::core::domain::operation_validate::validate_shell_load_patch;
use crate::core::domain::transform;
use crate::models::properties::PropertyPatch;
use crate::models::edits::PropertyDelta;
use crate::models::geometry::{FrameId, NodeId, ShellId};

/// Commit one Save across all selected objects as a single history entry.
pub(crate) fn apply_property_patch(
    model: &mut Target<'_>,
    history: &mut History,
    nodes: &[NodeId],
    frames: &[FrameId],
    shells: &[ShellId],
    patch: PropertyPatch,
) -> Result<(), &'static str> {
    if !patch.shell_loads.is_empty() {
        validate_shell_load_patch(
            shells,
            &patch.shell_loads,
            &model.geometry.shells,
            &model.assignments.loads,
        )?;
    }

    let mut prev = PropertyDelta::default();
    let mut next = PropertyDelta::default();
    let positions = node::plan_nodes(model, nodes, &patch, &mut prev, &mut next)?;
    let moved = transform::plan_move(model.geometry, positions)?;
    frame::plan_frames(model, frames, &patch, &moved, &mut prev, &mut next)?;
    shell::plan_shells(model, shells, &patch, &moved, &mut prev, &mut next)?;
    restraint::capture_restraint_patch(model, nodes, &patch, &mut prev);
    load::capture_load_patch(model, nodes, frames, shells, &patch, &mut prev);

    apply_geometry(model, &next);
    restraint::apply_restraint_patch(model, nodes, &patch);
    load::apply_loads(model, nodes, frames, shells, &patch);

    restraint::capture_restraint_patch(model, nodes, &patch, &mut next);
    load::capture_load_patch(model, nodes, frames, shells, &patch, &mut next);

    if prev != next {
        history.record(Entry::from_pair(prev, next, apply_property_delta));
    }
    Ok(())
}

/// Apply changes to geometry and its property stores.
fn apply_geometry(model: &mut Target<'_>, delta: &PropertyDelta) {
    if !delta.nodes.is_empty() {
        std::sync::Arc::make_mut(&mut model.geometry.nodes).apply_changes(&delta.nodes);
    }
    if !delta.frames.is_empty() {
        std::sync::Arc::make_mut(&mut model.geometry.frames).apply_changes(&delta.frames);
    }
    if !delta.shells.is_empty() {
        std::sync::Arc::make_mut(&mut model.geometry.shells).apply_changes(&delta.shells);
    }
    if !delta.frame_properties.is_empty() {
        std::sync::Arc::make_mut(&mut model.assignments.frame_assignments).apply_changes(&delta.frame_properties);
    }
    if !delta.shell_properties.is_empty() {
        std::sync::Arc::make_mut(&mut model.assignments.shell_assignments).apply_changes(&delta.shell_properties);
    }
}

/// Restore geometry, restraints and loads for a history step.
pub(super) fn apply_property_delta(model: &mut Target<'_>, delta: &PropertyDelta) {
    apply_geometry(model, delta);
    if !delta.restraints.is_empty() {
        std::sync::Arc::make_mut(&mut model.assignments.restraints).apply_changes(&delta.restraints);
    }
    if !delta.node_loads.is_empty() {
        let cases = std::sync::Arc::make_mut(&mut model.assignments.loads);
        for &(case_id, node_id, value) in &delta.node_loads {
            if let Some(case) = cases.get_mut(case_id) {
                std::sync::Arc::make_mut(&mut case.node_loads).set(node_id, value);
            }
        }
    }
    if !delta.frame_loads.is_empty() {
        let cases = std::sync::Arc::make_mut(&mut model.assignments.loads);
        for &(case_id, frame_id, value) in &delta.frame_loads {
            if let Some(case) = cases.get_mut(case_id) {
                std::sync::Arc::make_mut(&mut case.frame_loads).set(frame_id, value);
            }
        }
    }
    if !delta.shell_loads.is_empty() {
        let cases = std::sync::Arc::make_mut(&mut model.assignments.loads);
        for &(case_id, shell_id, value) in &delta.shell_loads {
            if let Some(case) = cases.get_mut(case_id) {
                std::sync::Arc::make_mut(&mut case.shell_loads).set(shell_id, value);
            }
        }
    }
}
