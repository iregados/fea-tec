use iced::Element;
use iced::widget::{column, text};

use super::ViewModel;
use crate::core::components::input;
use crate::core::theme::{sizes, typography};

pub(super) fn inputs<'a>(
    model: &'a ViewModel,
    top_flange_width: &str,
    bottom_flange_width: &str,
    height: &str,
    top_flange_thickness: &str,
    bottom_flange_thickness: &str,
    web_thickness: &str,
) -> Element<'a, ()> {
    column![
        column![
            text("Height (h) [m]").size(typography::NORMAL),
            input("", height).on_input(|value| model.edit_height(value)),
        ],
        column![
            text("Top flange width (bft) [m]").size(typography::NORMAL),
            input("", top_flange_width).on_input(|value| model.edit_top_flange_width(value)),
        ],
        column![
            text("Top flange thickness (tft) [m]").size(typography::NORMAL),
            input("", top_flange_thickness)
                .on_input(|value| model.edit_top_flange_thickness(value)),
        ],
        column![
            text("Bottom flange width (bfb) [m]").size(typography::NORMAL),
            input("", bottom_flange_width)
                .on_input(|value| model.edit_bottom_flange_width(value)),
        ],
        column![
            text("Bottom flange thickness (tfb) [m]").size(typography::NORMAL),
            input("", bottom_flange_thickness)
                .on_input(|value| model.edit_bottom_flange_thickness(value)),
        ],
        column![
            text("Web thickness (tw) [m]").size(typography::NORMAL),
            input("", web_thickness).on_input(|value| model.edit_web_thickness(value)),
        ],
    ]
    .spacing(sizes::FIELD_GAP)
    .into()
}
