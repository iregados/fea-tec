use std::sync::Arc;

use crate::core::domain::form_validate;
use crate::edit::{History, Target, history::Entry};
use crate::models::viewport::ViewportCursor;

/// Resolve the viewport pick and submit it through the same node creation path.
pub(crate) fn create_node_from_cursor(
    model: &mut Target<'_>,
    history: &mut History,
    cursor: Option<ViewportCursor>,
) -> Result<(), &'static str> {
    create_node(model, history, form_validate::node::picked_position(cursor)?)
}

/// Validate and insert a node as one undoable edit.
pub(crate) fn create_node(
    model: &mut Target<'_>,
    history: &mut History,
    position: [f64; 3],
) -> Result<(), &'static str> {
    let node = form_validate::node::validate_create(position, &model.geometry.nodes)?;
    let id = Arc::make_mut(&mut model.geometry.nodes).insert(node.clone());
    history.record(Entry::from_pair(
        (id, None),
        (id, Some(node)),
        |model, (id, node)| {
            Arc::make_mut(&mut model.geometry.nodes).set(*id, node.clone());
        },
    ));
    Ok(())
}
