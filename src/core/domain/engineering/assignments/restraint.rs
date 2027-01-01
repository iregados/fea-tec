use crate::models::assignments::Restraint;
use crate::models::utils::{EntityStore, NodeId};

/// Capture only changed restraints, storing free nodes without an assignment.
pub(crate) fn resolve_restraint_changes(
    items: &EntityStore<NodeId, Restraint>,
    nodes: &[NodeId],
    restraint: Option<Restraint>,
    mut capture: impl FnMut(NodeId, Option<Restraint>, Option<Restraint>),
) {
    let Some(restraint) = restraint else { return };
    let updated = (restraint != Restraint::FREE).then_some(restraint);
    for &id in nodes {
        let old = items.get(id).copied();
        if old != updated {
            capture(id, old, updated);
        }
    }
}
