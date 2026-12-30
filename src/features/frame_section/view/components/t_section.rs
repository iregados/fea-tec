use iced::Element;
use iced::widget::{column, text};

use super::ViewModel;
use crate::core::components::input;
use crate::core::theme::{sizes, typography};

pub(super) fn inputs<'a>(
    model: &'a ViewModel,
    flange_width: &str,
    height: &str,
    flange_thickness: &str,
    web_thickness: &str,
) -> Element<'a, ()> {
    column![
        column![
            text("Flange width (bf) [m]").size(typography::NORMAL),
            input("", flange_width).on_input(|value| model.edit_flange_width(value)),
        ],
        column![
            text("Height (h) [m]").size(typography::NORMAL),
            input("", height).on_input(|value| model.edit_height(value)),
        ],
        column![
            text("Flange thickness (tf) [m]").size(typography::NORMAL),
            input("", flange_thickness).on_input(|value| model.edit_flange_thickness(value)),
        ],
        column![
            text("Web thickness (tw) [m]").size(typography::NORMAL),
            input("", web_thickness).on_input(|value| model.edit_web_thickness(value)),
        ],
    ]
    .spacing(sizes::FIELD_GAP)
    .into()
}
