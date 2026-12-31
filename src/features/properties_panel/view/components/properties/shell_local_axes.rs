use iced::Element;

use super::super::super::super::domain::format_field_value;
use super::super::super::{Message, ViewModel};
use crate::core::components::{component_field, field, input};
use crate::core::theme::sizes;
use crate::models::geometry::{Shell, ShellId};
use crate::models::utils::EntityStore;

pub(super) fn view<'a>(
    _model: &'a ViewModel,
    shells: &[ShellId],
    geo_shells: &EntityStore<ShellId, Shell>,
    angle_edit: Option<&String>,
) -> Element<'a, Message> {
    let base_angle = super::super::super::super::domain::shell::angle(shells, geo_shells);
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
            input(placeholder, &value).on_input(Message::EditShellAngle),
        ),
    )
}
