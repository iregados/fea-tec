use iced::Element;
use iced::widget::column;

use super::super::view_model::{DimField, Message};
use crate::core::components::{field, input};
use crate::core::theme::sizes;

/// Render the t section dimensions in metres.
pub(super) fn t_section_dimensions<'a>(
    flange_width: &str,
    height: &str,
    flange_thickness: &str,
    web_thickness: &str,
) -> Element<'a, Message> {
    column![
        field(
            "Flange width (bf) [m]",
            input("", flange_width).on_input(|v| Message::EditDim(DimField::FlangeWidth, v)),
        ),
        field(
            "Height (h) [m]",
            input("", height).on_input(|v| Message::EditDim(DimField::Height, v)),
        ),
        field(
            "Flange thickness (tf) [m]",
            input("", flange_thickness).on_input(|v| Message::EditDim(DimField::FlangeThickness, v)),
        ),
        field(
            "Web thickness (tw) [m]",
            input("", web_thickness).on_input(|v| Message::EditDim(DimField::WebThickness, v)),
        ),
    ]
    .spacing(sizes::FIELD_GAP)
    .into()
}
