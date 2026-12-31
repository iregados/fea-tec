use crate::models::assignments::Restraint;
use crate::models::utils::{EntityStore, NodeId};

/// Assigns all six degrees of freedom to each selected node.
pub(crate) fn assign(
    state: &mut EntityStore<NodeId, Restraint>,
    nodes: &[NodeId],
    restraint: Restraint,
) {
    let value = (restraint != Restraint::FREE).then_some(restraint);
    for &node in nodes {
        state.set(node, value);
    }
}
