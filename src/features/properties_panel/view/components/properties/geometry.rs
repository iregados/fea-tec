use iced::widget::column;
use iced::Element;

use super::super::super::{Message, ViewModel};
use super::super::super::view_model::Edits;
use crate::core::components::{field, input};
use crate::core::theme::sizes;
use crate::models::geometry::{Node, NodeId};
use crate::models::utils::EntityStore;

pub(super) fn view<'a>(
    _model: &'a ViewModel,
    nodes: &[NodeId],
    nodes_only: bool,
    geo_nodes: &EntityStore<NodeId, Node>,
    edits: &Edits,
) -> Element<'a, Message> {
    let mut geo_form = column![].spacing(sizes::FIELD_GAP);
    if let [i] = nodes && nodes_only && let Some(node) = geo_nodes.get(*i) {
        let label = &node.label;
        geo_form = geo_form.push(
            field(
                "Label",
                input("Label", edits.label.as_deref().unwrap_or(label))
                    .on_input(Message::EditLabel),
            ),
        );
    }
    let current = super::super::super::super::domain::node::coordinates(nodes, geo_nodes).map(|v| v.map(|n| n.to_string()));
    let fields = std::array::from_fn(|i| {
        edits.coordinates[i].as_deref().or(current[i].as_deref())
    });
    let coordinates = super::super::coordinate_fields(fields, None, Message::EditCoord);
    geo_form.push(field("Coordinates", coordinates)).into()
}
