use iced::Element;
use iced::widget::{column, text};

use super::ViewModel;
use crate::core::components::input;
use crate::core::theme::{sizes, typography};

pub(super) fn inputs<'a>(model: &'a ViewModel, width: &str, height: &str) -> Element<'a, ()> {
    column![
        column![
            text("Width (b) [m]").size(typography::NORMAL),
            input("", width).on_input(|value| model.edit_width(value)),
        ],
        column![
            text("Height (h) [m]").size(typography::NORMAL),
            input("", height).on_input(|value| model.edit_height(value)),
        ],
    ]
    .spacing(sizes::FIELD_GAP)
    .into()
}
