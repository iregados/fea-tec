use crate::edit::Target;
use crate::models::edits::PropertyDelta;
use crate::models::properties::PropertyPatch;
use crate::core::domain::assignments::restraint;
use crate::models::geometry::NodeId;

/// Applies or clears nodal restraint edits for the selected nodes.
pub(super) fn apply_restraint_patch(
    model: &mut Target<'_>,
    nodes: &[NodeId],
    patch: &PropertyPatch,
) {
    if let Some(restraint) = patch.restraint {
        restraint::assign(std::sync::Arc::make_mut(&mut model.assignments.restraints), nodes, restraint);
    }
}

/// Captures affected nodal restraints for undo/redo diffing.
pub(super) fn capture_restraint_patch(
    model: &Target<'_>,
    nodes: &[NodeId],
    patch: &PropertyPatch,
    delta: &mut PropertyDelta,
) {
    if patch.restraint.is_some() {
        let items = &model.assignments.restraints;
        for &i in nodes {
            delta.restraints.push((i, items.get(i).copied()));
        }
    }
}
