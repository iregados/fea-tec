use iced::Element;
use iced::widget::{column, text};

use super::ViewModel;
use crate::core::components::input;
use crate::core::theme::{sizes, typography};

pub(super) fn inputs<'a>(
    model: &'a ViewModel,
    outer_diameter: &str,
    wall_thickness: &str,
) -> Element<'a, ()> {
    column![
        column![
            text("Outer diameter (D) [m]").size(typography::NORMAL),
            input("", outer_diameter).on_input(|value| model.edit_outer_diameter(value)),
        ],
        column![
            text("Wall thickness (t) [m]").size(typography::NORMAL),
            input("", wall_thickness).on_input(|value| model.edit_wall_thickness(value)),
        ],
    ]
    .spacing(sizes::FIELD_GAP)
    .into()
}
