use iced::widget::{column, container, row, space, text};
use iced::{Alignment, Element, Fill};

use super::super::{Message, ViewModel};
use crate::app::state::LoadsState;
use crate::core::components::{list, modal, text_button, toggle};
use crate::core::theme::{colors, sizes, typography};

/// Show the load case selection and enable Run when files are available.
pub(crate) fn run_dialog<'a>(
    model: &'a ViewModel,
    cases: &LoadsState,
    files_busy: bool,
) -> Option<Element<'a, Message>> {
    let selected = model.ready_selection()?;
    let count = selected.len();
    let items = cases.iter_sorted().into_iter().map(|(id, case)| {
        let checked = selected.contains(&id);
        let item = toggle(&case.name, checked, move |on| Message::Toggle(id, on));
        container(item).padding(sizes::NAV_GAP).into()
    });
    let heading = row![
        text("Load cases").size(typography::SUBTITLE),
        space::horizontal(),
        text(format!("{count} of {} selected", cases.len()))
            .size(typography::SMALL).style(colors::muted),
    ].align_y(Alignment::Center);
    let mut body = column![heading, list(items, "No load cases available")].spacing(sizes::INSET);
    if count == 0 {
        body = body.push(text("Select at least one load case.").style(colors::muted).size(typography::SMALL));
    }
    let mut run = text_button("Run");
    if count > 0 && !files_busy {
        run = run.on_press(Message::Run);
    }
    Some(modal(
        "Run analysis",
        (sizes::RUN_DIALOG_WIDTH, sizes::RUN_DIALOG_HEIGHT),
        body.width(Fill),
        run,
        || Message::Close,
    ))
}
