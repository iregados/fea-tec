use iced::Element;
use iced::widget::{column, text};

use super::super::view_model::{DimField, Message};
use crate::core::components::input;
use crate::core::theme::{sizes, typography};

pub(super) fn inputs<'a>(width: &str, height: &str) -> Element<'a, Message> {
    column![
        column![
            text("Width (b) [m]").size(typography::NORMAL),
            input("", width).on_input(|v| Message::EditDim(DimField::Width, v)),
        ],
        column![
            text("Height (h) [m]").size(typography::NORMAL),
            input("", height).on_input(|v| Message::EditDim(DimField::Height, v)),
        ],
    ]
    .spacing(sizes::FIELD_GAP)
    .into()
}
