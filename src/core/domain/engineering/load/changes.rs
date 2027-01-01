use crate::core::domain::operation_validate::validate_shell_load_patch;
use super::{frame, node, shell};
use crate::models::edits::ActionDelta;
use crate::models::geometry::{Frame, FrameId, Node, NodeId, Shell, ShellId};
use crate::models::load::{FrameLoadPatch, LoadCase, LoadCaseId, NodeLoadPatch, ShellLoadPatch};
use crate::models::utils::{EntityId, EntityStore};

/// Check the selected node or frame targets before calculating assignments.
fn validate_load_assignments<Id: EntityId, T>(
    ids: &[Id],
    geometry: &EntityStore<Id, T>,
) -> Result<(), &'static str> {
    if ids.is_empty() || ids.iter().any(|&id| !geometry.contains(id)) {
        return Err("Select existing objects to assign loads.");
    }
    Ok(())
}

/// Capture only assignments whose stored value changes.
fn collect_changed_assignments<Id: EntityId, Load: Copy + Default + PartialEq>(
    case: LoadCaseId,
    ids: &[Id],
    loads: &EntityStore<Id, Load>,
    update: impl Fn(Load) -> Option<Load>,
    prev: &mut Vec<(LoadCaseId, Id, Option<Load>)>,
    next: &mut Vec<(LoadCaseId, Id, Option<Load>)>,
) {
    for &id in ids {
        let before = loads.get(id).copied();
        let after = update(before.unwrap_or_default());
        if before != after {
            prev.push((case, id, before));
            next.push((case, id, after));
        }
    }
}

/// Calculate node load changes across the selected nodes.
pub(crate) fn calculate_node_load_changes(
    ids: &[NodeId],
    geometry: &EntityStore<NodeId, Node>,
    edits: &[(LoadCaseId, NodeLoadPatch)],
    cases: &EntityStore<LoadCaseId, LoadCase>,
    prev: &mut ActionDelta,
    next: &mut ActionDelta,
) -> Result<(), &'static str> {
    if edits.is_empty() {
        return Ok(());
    }
    validate_load_assignments(ids, geometry)?;
    for &(id, edit) in edits {
        let case = cases.get(id).ok_or("The node load case no longer exists.")?;
        collect_changed_assignments(
            id,
            ids,
            &case.node_loads,
            |load| node::apply_patch(load, edit),
            &mut prev.node_loads,
            &mut next.node_loads,
        );
    }
    Ok(())
}

/// Calculate frame load changes across the selected frames.
pub(crate) fn calculate_frame_load_changes(
    ids: &[FrameId],
    geometry: &EntityStore<FrameId, Frame>,
    edits: &[(LoadCaseId, FrameLoadPatch)],
    cases: &EntityStore<LoadCaseId, LoadCase>,
    prev: &mut ActionDelta,
    next: &mut ActionDelta,
) -> Result<(), &'static str> {
    if edits.is_empty() {
        return Ok(());
    }
    validate_load_assignments(ids, geometry)?;
    for &(id, edit) in edits {
        let case = cases.get(id).ok_or("The frame load case no longer exists.")?;
        collect_changed_assignments(
            id,
            ids,
            &case.frame_loads,
            |load| frame::apply_patch(load, edit),
            &mut prev.frame_loads,
            &mut next.frame_loads,
        );
    }
    Ok(())
}

/// Calculate shell load changes across the selected shells.
pub(crate) fn calculate_shell_load_changes(
    ids: &[ShellId],
    geometry: &EntityStore<ShellId, Shell>,
    edits: &[(LoadCaseId, ShellLoadPatch)],
    cases: &EntityStore<LoadCaseId, LoadCase>,
    prev: &mut ActionDelta,
    next: &mut ActionDelta,
) -> Result<(), &'static str> {
    if edits.is_empty() {
        return Ok(());
    }
    validate_shell_load_patch(ids, edits, geometry, cases)?;
    for &(id, edit) in edits {
        let case = cases.get(id).expect("Shell load cases were validated above");
        collect_changed_assignments(
            id,
            ids,
            &case.shell_loads,
            |load| shell::apply_patch(load, edit),
            &mut prev.shell_loads,
            &mut next.shell_loads,
        );
    }
    Ok(())
}
