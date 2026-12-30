mod display;
mod loads;
mod panel;

use iced::widget::{Space, column, container, mouse_area, row, stack};
use iced::{Alignment, Element, Fill};

use super::super::domain::{NamedOption, Popover};
use super::ViewModel;
use crate::core::theme::sizes;
use crate::models::load::{LoadCaseId, LoadState};

pub(crate) fn view<'a>(
    dark: bool,
    model: &'a ViewModel,
    loads: &LoadState,
    show_loads: bool,
    set_loads: impl Fn(bool) + Copy + 'a,
    tree_open: bool,
    toggle_tree: impl Fn() + 'a,
) -> Element<'a, ()> {
    let v = model.visibility(show_loads);
    let popover = model.popover();

    let first_case_id = loads.cases.first().map(|case| case.id);
    let set_loads = move |show| {
        if show && model.displayed_case().get().is_none() && let Some(id) = first_case_id {
            model.display_case(id);
        }
        set_loads(show);
    };
    let loads_pill = loads::pill(
        dark,
        model,
        v,
        set_loads,
        popover == Some(Popover::Loads),
    );
    let display_pill = display::pill(
        dark,
        model,
        v,
        popover == Some(Popover::Display),
        tree_open,
        toggle_tree,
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
                .cases
                .iter()
                .map(|case| NamedOption {
                    id: case.id,
                    name: case.name.clone(),
                })
                .collect();
            let selected = model
                .displayed_case()
                .get()
                .and_then(|id| choices.iter().find(|opt| opt.id == id).cloned());
            loads::popover(model, v, choices, selected, set_loads)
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

    stack![backdrop.map(|_| model.close()), foreground].into()
}
