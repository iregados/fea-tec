use super::util::commit_element_changes;
use crate::core::domain::{assignments, form_validate, geometry, load, transform};
use crate::edit::{History, Target};
use crate::models::edits::ActionDelta;
use crate::models::geometry::{FrameId, NodeId, ShellId};
use crate::models::properties::PropertyPatch;

/// Save all changed element properties and dependent geometry in one history entry.
pub(crate) fn save_element_properties(
    model: &mut Target<'_>,
    history: &mut History,
    nodes: &[NodeId],
    frames: &[FrameId],
    shells: &[ShellId],
    edits: PropertyPatch,
) -> Result<(), &'static str> {
    let mut prev = ActionDelta::default();
    let mut next = ActionDelta::default();
    let geometry = &model.geometry;
    let assignments = &model.assignments;

    let positions = form_validate::node::resolve_node_changes(
        &geometry.nodes, nodes, &edits, |id, old, updated| {
            prev.nodes.push((id, Some(old.clone())));
            next.nodes.push((id, Some(updated)));
        },
    )?;
    let moved = transform::plan_move(geometry, &positions)?;
    geometry::frame::plan_frame_geometry_changes(
        &geometry.nodes, &geometry.frames, frames, &edits, &positions, moved.frames,
        |id, old, updated| {
            prev.frames.push((id, Some(old.clone())));
            next.frames.push((id, Some(updated)));
        },
    )?;
    geometry::shell::resolve_shell_geometry_changes(
        &geometry.nodes, &geometry.shells, shells, &edits, &positions, moved.shells,
        |id, old, updated| {
            prev.shells.push((id, Some(old.clone())));
            next.shells.push((id, Some(updated)));
        },
    )?;

    assignments::resolve_frame_assignment_changes(
        &assignments.frame_assignments, frames, &edits, |id, old, updated| {
            prev.frame_properties.push((id, old.cloned()));
            next.frame_properties.push((id, updated));
        },
    );
    assignments::resolve_shell_assignment_changes(
        &assignments.shell_assignments, shells, &edits, |id, old, updated| {
            prev.shell_properties.push((id, old.cloned()));
            next.shell_properties.push((id, updated));
        },
    );
    assignments::restraint::resolve_restraint_changes(
        &assignments.restraints, nodes, edits.restraint, |id, old, updated| {
            prev.restraints.push((id, old));
            next.restraints.push((id, updated));
        },
    );

    let cases = &assignments.loads;
    load::calculate_node_load_changes(
        nodes, &geometry.nodes, &edits.node_loads, cases, &mut prev, &mut next,
    )?;
    load::calculate_frame_load_changes(
        frames, &geometry.frames, &edits.frame_loads, cases, &mut prev, &mut next,
    )?;
    load::calculate_shell_load_changes(
        shells, &geometry.shells, &edits.shell_loads, cases, &mut prev, &mut next,
    )?;

    if prev != next {
        commit_element_changes(model, history, prev, next);
    }
    Ok(())
}
