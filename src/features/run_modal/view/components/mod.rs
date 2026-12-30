use iced::widget::{column, container, row, space, text};
use iced::{Alignment, Element, Fill};

use super::{ViewModel, view_model::Status};
use crate::core::components::{list, modal, text_button, toggle};
use crate::core::theme::{colors, sizes, typography};
use crate::models::load::LoadCase;

pub(crate) fn view<'a>(
    model: &'a ViewModel,
    cases: &[LoadCase],
    files_busy: bool,
    on_run: impl Fn() + 'a,
) -> Option<Element<'a, ()>> {
    let state = model.session();
    let session = state.as_ref()?;
    if !matches!(session.status, Status::Ready) {
        return None;
    }
    let count = session.selected.len();
    let items = cases.iter().map(|case| {
        let id = case.id;
        let checked = session.selected.contains(&id);
        let item = toggle(&case.name, checked, move |on| model.toggle(id, on));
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
        run = run.on_press_with(on_run);
    }
    Some(modal(
        "Run analysis",
        (sizes::RUN_DIALOG_WIDTH, sizes::RUN_DIALOG_HEIGHT),
        body.width(Fill),
        run,
        || model.close(),
    ))
}
