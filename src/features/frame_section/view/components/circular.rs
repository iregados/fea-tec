use iced::Element;

use super::super::view_model::{DimField, Message};
use crate::core::components::{field, input};

/// Render the circular dimensions in metres.
pub(super) fn circular_dimensions<'a>(diameter: &str) -> Element<'a, Message> {
    field(
        "Diameter (D) [m]",
        input("", diameter).on_input(|v| Message::EditDim(DimField::Diameter, v)),
    )
}
