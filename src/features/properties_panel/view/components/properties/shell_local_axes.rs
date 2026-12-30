use iced::Element;

use super::super::super::super::domain::format_field_value;
use super::super::super::ViewModel;
use crate::core::components::{component_field, field, input};
use crate::core::theme::sizes;
use crate::models::geometry::Shell;

pub(super) fn view<'a>(
    model: &'a ViewModel,
    shells: &[usize],
    geo_shells: &[Shell],
    angle_edit: Option<&String>,
) -> Element<'a, ()> {
    let base_angle = shells.first().and_then(|&i| geo_shells.get(i)).map(|s| s.angle_deg)
        .filter(|&angle| shells.iter().all(|&i| geo_shells.get(i).is_some_and(|s| s.angle_deg == angle)));
    let (value, placeholder) = if let Some(edited) = angle_edit {
        (edited.clone(), "0")
    } else if let Some(v) = base_angle {
        (format_field_value(v), "0")
    } else {
        (String::new(), "Mixed")
    };

    field(
        "Rotate around axis 3 [deg]",
        component_field(
            "R3",
            sizes::AXIS_LABEL_WIDTH,
            input(placeholder, &value).on_input(move |v| model.edit_shell_angle(v)),
        ),
    )
}
