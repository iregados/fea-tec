use iced::Element;
use iced::widget::{column, text};

use super::super::view_model::{DimField, Message};
use crate::core::components::input;
use crate::core::theme::{sizes, typography};

pub(super) fn inputs<'a>(
    outer_diameter: &str,
    wall_thickness: &str,
) -> Element<'a, Message> {
    column![
        column![
            text("Outer diameter (D) [m]").size(typography::NORMAL),
            input("", outer_diameter).on_input(|v| Message::EditDim(DimField::OuterDiameter, v)),
        ],
        column![
            text("Wall thickness (t) [m]").size(typography::NORMAL),
            input("", wall_thickness).on_input(|v| Message::EditDim(DimField::WallThickness, v)),
        ],
    ]
    .spacing(sizes::FIELD_GAP)
    .into()
}
