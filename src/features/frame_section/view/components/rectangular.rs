use iced::Element;
use iced::widget::column;

use super::super::view_model::{DimField, Message};
use crate::core::components::{field, input};
use crate::core::theme::sizes;

/// Render the rectangular dimensions in metres.
pub(super) fn rectangular_dimensions<'a>(width: &str, height: &str) -> Element<'a, Message> {
    column![
        field(
            "Width (b) [m]",
            input("", width).on_input(|v| Message::EditDim(DimField::Width, v)),
        ),
        field(
            "Height (h) [m]",
            input("", height).on_input(|v| Message::EditDim(DimField::Height, v)),
        ),
    ]
    .spacing(sizes::FIELD_GAP)
    .into()
}
