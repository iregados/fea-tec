use iced::Element;
use iced::widget::column;

use super::super::view_model::{DimField, Message};
use crate::core::components::{field, input};
use crate::core::theme::sizes;

/// Render the hollow circular dimensions in metres.
pub(super) fn hollow_circular_dimensions<'a>(
    outer_diameter: &str,
    wall_thickness: &str,
) -> Element<'a, Message> {
    column![
        field(
            "Outer diameter (D) [m]",
            input("", outer_diameter).on_input(|v| Message::EditDim(DimField::OuterDiameter, v)),
        ),
        field(
            "Wall thickness (t) [m]",
            input("", wall_thickness).on_input(|v| Message::EditDim(DimField::WallThickness, v)),
        ),
    ]
    .spacing(sizes::FIELD_GAP)
    .into()
}
