mod display;
mod loads;
mod panel;

use iced::widget::{Space, column, container, mouse_area, row, stack};
use iced::{Alignment, Element, Fill};

use super::super::domain::{NamedOption, Popover};
use super::{Message, ViewModel};
use crate::core::theme::sizes;
use crate::models::load::{LoadCase, LoadCaseId};
use crate::models::state::ViewportState;
use crate::models::utils::EntityStore;

pub(crate) fn view<'a>(
    dark: bool,
    model: &'a ViewModel,
    loads: &EntityStore<LoadCaseId, LoadCase>,
    viewport: &ViewportState,
    tree_open: bool,
) -> Element<'a, Message> {
    let v = viewport.visibility;
    let popover = model.popover();

    let first_case_id = loads.iter_sorted().into_iter().next().map(|(id, _)| id);
    let loads_pill = loads::pill(
        dark,
        v,
        first_case_id,
        popover == Some(Popover::Loads),
    );
    let display_pill = display::pill(
        dark,
        v,
        popover == Some(Popover::Display),
        tree_open,
    );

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
        Popover::Display => display::popover(model, v),
        Popover::Loads => {
            let choices: Vec<NamedOption<LoadCaseId>> = loads
                .iter_sorted()
                .into_iter()
                .map(|(id, case)| NamedOption {
                    id,
                    name: case.name.clone(),
                })
                .collect();
            let selected = viewport.displayed_case
                .and_then(|id| choices.iter().find(|opt| opt.id == id).cloned());
            loads::popover(v, choices, selected)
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

    let backdrop: Element<'_, bool> = mouse_area(Space::new().width(Fill).height(Fill))
        .on_press(true)
        .into();

    stack![backdrop.map(|_| Message::Close), foreground].into()
}
