use iced::Element;
use iced::widget::{column, text};

use super::super::view_model::{DimField, Message};
use crate::core::components::input;
use crate::core::theme::{sizes, typography};

pub(super) fn inputs<'a>(
    flange_width: &str,
    height: &str,
    flange_thickness: &str,
    web_thickness: &str,
) -> Element<'a, Message> {
    column![
        column![
            text("Flange width (bf) [m]").size(typography::NORMAL),
            input("", flange_width).on_input(|v| Message::EditDim(DimField::FlangeWidth, v)),
        ],
        column![
            text("Height (h) [m]").size(typography::NORMAL),
            input("", height).on_input(|v| Message::EditDim(DimField::Height, v)),
        ],
        column![
            text("Flange thickness (tf) [m]").size(typography::NORMAL),
            input("", flange_thickness).on_input(|v| Message::EditDim(DimField::FlangeThickness, v)),
        ],
        column![
            text("Web thickness (tw) [m]").size(typography::NORMAL),
            input("", web_thickness).on_input(|v| Message::EditDim(DimField::WebThickness, v)),
        ],
    ]
    .spacing(sizes::FIELD_GAP)
    .into()
}
