use iced::widget::column;
use iced::Element;

use super::super::super::super::domain::common_coordinates;
use super::super::super::ViewModel;
use super::super::super::view_model::Edits;
use crate::core::components::{field, input};
use crate::core::theme::sizes;
use crate::models::geometry::Node;

pub(super) fn view<'a>(
    model: &'a ViewModel,
    nodes: &[usize],
    nodes_only: bool,
    geo_nodes: &[Node],
    edits: &Edits,
) -> Element<'a, ()> {
    let mut geo_form = column![].spacing(sizes::FIELD_GAP);
    if let [i] = nodes && nodes_only {
        let label = &geo_nodes[*i].label;
        geo_form = geo_form.push(
            field(
                "Label",
                input("Label", edits.label.as_deref().unwrap_or(label))
                    .on_input(move |value| model.edit_label(value)),
            ),
        );
    }
    let current = common_coordinates(nodes, geo_nodes).map(|v| v.map(|n| n.to_string()));
    let fields = std::array::from_fn(|i| {
        edits.coordinates[i].as_deref().or(current[i].as_deref())
    });
    let coordinates = super::super::coordinate_fields(fields, None, move |axis, value| {
        model.edit_coordinate(axis, value);
    });
    geo_form.push(field("Coordinates", coordinates)).into()
}
