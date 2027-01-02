use iced::widget::{Space, column, container, mouse_area, row, stack};
use iced::{Alignment, Element, Fill};

use super::super::super::domain::{LoadCaseOption, Popover};
use super::super::{Message, ViewModel};
use super::{display, loads, panel};
use crate::app::state::{LoadsState, ViewportState};
use crate::core::theme::sizes;

/// Render the floating viewport display and load pills with their active popover.
pub(crate) fn view<'a>(
    dark: bool,
    model: &'a ViewModel,
    loads: &LoadsState,
    viewport: &ViewportState,
    tree_open: bool,
) -> Element<'a, Message> {
    let v = viewport.visibility;
    let popover = model.active_popover();

    let first_case_id = loads.iter_sorted().into_iter().next().map(|(id, _)| id);
    let loads_pill = loads::loads_pill(dark, v, first_case_id, popover == Some(Popover::Loads));
    let display_pill = display::display_pill(dark, v, popover == Some(Popover::Display), tree_open);

    let pills = row![loads_pill, display_pill]
        .align_y(Alignment::Center)
        .spacing(sizes::FIELD_GAP);

    let Some(active_popover) = popover else {
        return container(pills)
            .padding(sizes::INSET)
            .align_right(Fill)
            .align_top(Fill)
            .into();
    };

    let popover_content = match active_popover {
        Popover::Display => display::display_popover(model, v),
        Popover::Loads => {
            let choices: Vec<LoadCaseOption> = loads
                .iter_sorted()
                .into_iter()
                .map(|(id, case)| LoadCaseOption {
                    id,
                    name: case.name.clone(),
                })
                .collect();
            let selected = viewport
                .displayed_case
                .and_then(|id| choices.iter().find(|opt| opt.id == id).cloned());
            loads::loads_popover(v, first_case_id, choices, selected)
        }
    };

    let foreground = container(
        column![pills, panel::popover_card(popover_content)]
            .align_x(Alignment::End)
            .spacing(sizes::NAV_GAP),
    )
    .padding(sizes::INSET)
    .align_right(Fill)
    .align_top(Fill);

    let backdrop = mouse_area(Space::new().width(Fill).height(Fill)).on_press(Message::Close);

    stack![backdrop, foreground].into()
}
