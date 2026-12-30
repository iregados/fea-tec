use iced::widget::{column, row, text};
use iced::{Alignment, Element, Fill};

use super::super::super::super::domain::format_field_value;
use super::super::super::ViewModel;
use crate::core::components::{component_field, input, muted_button};
use crate::core::theme::{colors, sizes, typography};
use crate::models::geometry::{Node, common_node_angles};

pub(super) fn view<'a>(
    model: &'a ViewModel,
    nodes: &[usize],
    geo_nodes: &[Node],
    edits: &[Option<String>; 3],
) -> Element<'a, ()> {
    let base = common_node_angles(nodes, geo_nodes);
    let mut form = column![].spacing(sizes::FIELD_GAP);
    for (axis, label) in ["Rx", "Ry", "Rz"].into_iter().enumerate() {
        let (value, placeholder) = if let Some(edited) = &edits[axis] {
            (edited.clone(), "0")
        } else if let Some(v) = base[axis] {
            (format_field_value(v), "0")
        } else {
            (String::new(), "Mixed")
        };
        form = form.push(component_field(
            label,
            sizes::AXIS_LABEL_WIDTH,
            input(placeholder, &value).on_input(move |v| model.edit_node_angle(axis, v)),
        ));
    }
    column![
        row![
            text("Global rotation [deg]").size(typography::SMALL).style(colors::muted).width(Fill),
            muted_button("Reset").on_press_with(move || model.reset_node_axes()),
        ]
        .spacing(sizes::NAV_GAP)
        .align_y(Alignment::Center),
        form,
    ]
    .spacing(sizes::FIELD_GAP)
    .into()
}
