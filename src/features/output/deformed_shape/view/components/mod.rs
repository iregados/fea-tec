use iced::widget::{column, row, space, text};
use iced::{Alignment, Element, Fill};

use super::ViewModel;
use crate::core::result_session::Output;
use crate::models::deformed::DeformedView;
use crate::core::components::{list, list_item, modal, text_button};
use crate::core::theme::{colors, sizes, typography};
use crate::models::{ProjectSnapshot, load::LoadCase};

pub(crate) fn view<'a>(
    model: &'a ViewModel,
    cases: &[LoadCase],
    snapshot: impl Fn() -> Option<(std::path::PathBuf, ProjectSnapshot)> + 'a,
    display: impl Fn(Output<DeformedView>) + Clone + Send + 'static,
) -> Option<Element<'a, ()>> {
    let state = model.state();
    let session = state.session.as_ref()?;
    let items = cases.iter().map(|case| {
        let id = case.id;
        list_item(
            case.name.clone(),
            session.selected == Some(id),
            move || model.select(id),
            None,
        )
    });
    let heading = row![
        text("Load cases").size(typography::SUBTITLE),
        space::horizontal(),
        text(format!("{} available", cases.len()))
            .size(typography::SMALL)
            .style(colors::muted),
    ]
    .align_y(Alignment::Center);
    let mut body = column![heading, list(items, "No load cases available")].spacing(sizes::INSET);
    let status = if let Some(error) = &session.error {
        Some(text(error.clone()).size(typography::SMALL).style(colors::error))
    } else if session.loading {
        Some(text("Loading deformed shape…").size(typography::SMALL).style(colors::muted))
    } else {
        None
    };
    if let Some(message) = status {
        body = body.push(message);
    }
    let mut show = text_button("Show");
    if session.selected.is_some() && !session.loading {
        show = show.on_press_with(move || {
            model.show(&snapshot, display.clone());
        });
    }
    Some(modal(
        "Deformed shape",
        (sizes::DEFORMED_DIALOG_WIDTH, sizes::DEFORMED_DIALOG_HEIGHT),
        body.width(Fill),
        show,
        || model.close(),
    ))
}
