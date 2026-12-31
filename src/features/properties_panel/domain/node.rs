use crate::models::assignments::Restraint;
use crate::models::geometry::{Node, NodeId};
use crate::models::load::LoadCase;
use crate::models::utils::EntityStore;

use super::LoadSummary;

/// Compares restraints separately for each degree of freedom.
pub(in crate::features::properties_panel) fn restraint_dofs(
    nodes: &[NodeId],
    restraints: &EntityStore<NodeId, Restraint>,
) -> [Option<bool>; 6] {
    let Some((&first_id, rest)) = nodes.split_first() else {
        return [Some(false); 6];
    };
    let first = restraints.get(first_id).copied().unwrap_or(Restraint::FREE);
    let mut dofs = [const { None }; 6];
    for (i, slot) in dofs.iter_mut().enumerate() {
        let value = first.get(i);
        if rest
            .iter()
            .all(|&id| restraints.get(id).copied().unwrap_or(Restraint::FREE).get(i) == value)
        {
            *slot = Some(value);
        }
    }
    dofs
}

/// Finds matching load fields on selected nodes.
pub(in crate::features::properties_panel) fn load_fields(
    nodes: &[NodeId],
    case: Option<&LoadCase>,
) -> LoadSummary<6> {
    super::common_load_fields(nodes, |id| {
        let l = case.and_then(|c| c.node_loads.get(id)).copied().unwrap_or_default();
        (l.coord, std::array::from_fn(|i| l.get(i)))
    })
}

/// Finds shared node coordinates per axis.
pub(in crate::features::properties_panel) fn coordinates(
    ids: &[NodeId],
    nodes: &EntityStore<NodeId, Node>,
) -> [Option<f64>; 3] {
    common_values(ids, nodes, |node| node.position)
}

/// Finds shared node rotation angles per axis.
pub(in crate::features::properties_panel) fn angles(
    ids: &[NodeId],
    nodes: &EntityStore<NodeId, Node>,
) -> [Option<f64>; 3] {
    common_values(ids, nodes, |node| node.local_angles_deg)
}

/// Compares selected node values one axis at a time.
fn common_values(
    ids: &[NodeId],
    nodes: &EntityStore<NodeId, Node>,
    values: fn(&Node) -> [f64; 3],
) -> [Option<f64>; 3] {
    std::array::from_fn(|axis| {
        let (&first, rest) = ids.split_first()?;
        let value = values(nodes.get(first)?)[axis];
        rest.iter()
            .all(|&id| nodes.get(id).is_some_and(|n| values(n)[axis] == value))
            .then_some(value)
    })
}
