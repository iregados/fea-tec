use crate::edit::{History, Target};
use crate::models::edits::PropertyDelta;
use crate::models::properties::PropertyPatch;
use crate::edit::history::Entry;
use crate::core::domain::{form_validate, geometry};
use crate::models::geometry::NodeId;
use crate::models::utils::EntityStore;

/// Validate and insert a node as one undoable edit.
pub(crate) fn create_node(
    model: &mut Target<'_>,
    history: &mut History,
    position: [f64; 3],
) -> Result<(), &'static str> {
    let node = form_validate::node::validate_create(position, &model.geometry.nodes)?;
    let id = std::sync::Arc::make_mut(&mut model.geometry.nodes).insert(node.clone());
    history.record(Entry::from_pair(
        (id, None),
        (id, Some(node)),
        |model, (id, value)| {
            std::sync::Arc::make_mut(&mut model.geometry.nodes).set(*id, value.clone());
        },
    ));
    Ok(())
}

/// Capture the selected node changes for one property save.
pub(super) fn plan_nodes(
    model: &Target<'_>,
    selected: &[NodeId],
    patch: &PropertyPatch,
    prev: &mut PropertyDelta,
    next: &mut PropertyDelta,
) -> Result<EntityStore<NodeId, [f64; 3]>, &'static str> {
    let mut positions = EntityStore::new();
    if patch.position.iter().all(Option::is_none)
        && patch.node_axes.iter().all(Option::is_none)
        && patch.label.is_none()
    {
        return Ok(positions);
    }
    let nodes = &model.geometry.nodes;
    for &id in selected {
        let old = nodes.get(id).ok_or("Select an existing node.")?;
        let label = match &patch.label {
            Some(value) => form_validate::node::validate_label(id, value, nodes)?,
            None => old.label.clone(),
        };
        let position = std::array::from_fn(|i| patch.position[i].unwrap_or(old.position[i]));
        let angles = std::array::from_fn(|i| patch.node_axes[i].unwrap_or(old.local_angles_deg[i]));
        let node = geometry::node(label, position, angles)?;
        if node.position != old.position {
            positions.set(id, Some(position));
        }
        if node != *old {
            prev.nodes.push((id, Some(old.clone())));
            next.nodes.push((id, Some(node)));
        }
    }
    Ok(positions)
}
