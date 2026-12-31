use iced::Element;
use iced::widget::{column, text};

use super::super::view_model::{DimField, Message};
use crate::core::components::input;
use crate::core::theme::typography;

pub(super) fn inputs<'a>(diameter: &str) -> Element<'a, Message> {
    column![
        text("Diameter (D) [m]").size(typography::NORMAL),
        input("", diameter).on_input(|v| Message::EditDim(DimField::Diameter, v)),
    ]
    .into()
}
