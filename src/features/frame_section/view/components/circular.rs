use iced::Element;
use iced::widget::{column, text};

use super::ViewModel;
use crate::core::components::input;
use crate::core::theme::typography;

pub(super) fn inputs<'a>(model: &'a ViewModel, diameter: &str) -> Element<'a, ()> {
    column![
        text("Diameter (D) [m]").size(typography::NORMAL),
        input("", diameter).on_input(|value| model.edit_diameter(value)),
    ]
    .into()
}
