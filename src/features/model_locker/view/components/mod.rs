use iced::Element;

use super::ViewModel;
use crate::core::components::{Icon, action_button};

pub(crate) fn view<'a>(
    dark: bool,
    model: &'a ViewModel,
    file_busy: bool,
    clear_output: impl Fn() + 'a,
) -> Element<'a, ()> {
    let (icon, hint) = if model.locked() {
        (Icon::Locked, "Unlock model and delete .h5 results")
    } else {
        (Icon::Unlocked, "Model unlocked")
    };
    let enabled = model.locked() && !model.busy() && !file_busy;
    action_button(
        dark,
        icon,
        hint,
        enabled.then_some(move || model.unlock(&clear_output)),
    )
}
