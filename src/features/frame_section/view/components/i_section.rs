use iced::Element;
use iced::widget::column;

use super::super::view_model::{DimField, Message};
use crate::core::components::{field, input};
use crate::core::theme::sizes;

/// Render the i section dimensions in metres.
pub(super) fn i_section_dimensions<'a>(
    top_flange_width: &str,
    bottom_flange_width: &str,
    height: &str,
    top_flange_thickness: &str,
    bottom_flange_thickness: &str,
    web_thickness: &str,
) -> Element<'a, Message> {
    column![
        field(
            "Height (h) [m]",
            input("", height).on_input(|v| Message::EditDim(DimField::Height, v)),
        ),
        field(
            "Top flange width (bft) [m]",
            input("", top_flange_width).on_input(|v| Message::EditDim(DimField::TopFlangeWidth, v)),
        ),
        field(
            "Top flange thickness (tft) [m]",
            input("", top_flange_thickness).on_input(|v| Message::EditDim(DimField::TopFlangeThickness, v)),
        ),
        field(
            "Bottom flange width (bfb) [m]",
            input("", bottom_flange_width).on_input(|v| Message::EditDim(DimField::BottomFlangeWidth, v)),
        ),
        field(
            "Bottom flange thickness (tfb) [m]",
            input("", bottom_flange_thickness).on_input(|v| Message::EditDim(DimField::BottomFlangeThickness, v)),
        ),
        field(
            "Web thickness (tw) [m]",
            input("", web_thickness).on_input(|v| Message::EditDim(DimField::WebThickness, v)),
        ),
    ]
    .spacing(sizes::FIELD_GAP)
    .into()
}
