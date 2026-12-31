use iced::Element;
use iced::widget::{column, text};

use super::super::view_model::{DimField, Message};
use crate::core::components::input;
use crate::core::theme::{sizes, typography};

pub(super) fn inputs<'a>(
    top_flange_width: &str,
    bottom_flange_width: &str,
    height: &str,
    top_flange_thickness: &str,
    bottom_flange_thickness: &str,
    web_thickness: &str,
) -> Element<'a, Message> {
    column![
        column![
            text("Height (h) [m]").size(typography::NORMAL),
            input("", height).on_input(|v| Message::EditDim(DimField::Height, v)),
        ],
        column![
            text("Top flange width (bft) [m]").size(typography::NORMAL),
            input("", top_flange_width).on_input(|v| Message::EditDim(DimField::TopFlangeWidth, v)),
        ],
        column![
            text("Top flange thickness (tft) [m]").size(typography::NORMAL),
            input("", top_flange_thickness)
                .on_input(|v| Message::EditDim(DimField::TopFlangeThickness, v)),
        ],
        column![
            text("Bottom flange width (bfb) [m]").size(typography::NORMAL),
            input("", bottom_flange_width)
                .on_input(|v| Message::EditDim(DimField::BottomFlangeWidth, v)),
        ],
        column![
            text("Bottom flange thickness (tfb) [m]").size(typography::NORMAL),
            input("", bottom_flange_thickness)
                .on_input(|v| Message::EditDim(DimField::BottomFlangeThickness, v)),
        ],
        column![
            text("Web thickness (tw) [m]").size(typography::NORMAL),
            input("", web_thickness).on_input(|v| Message::EditDim(DimField::WebThickness, v)),
        ],
    ]
    .spacing(sizes::FIELD_GAP)
    .into()
}
