use iced::widget::{column, row, space, text};
use iced::{Alignment, Element, Fill};

use super::super::{Message, ViewModel};
use crate::core::components::{list, list_item, modal, text_button};
use crate::core::theme::{colors, sizes, typography};
use crate::models::{load::{LoadCase, LoadCaseId}, utils::EntityStore};

pub(crate) fn view<'a>(
    model: &'a ViewModel,
    cases: &EntityStore<LoadCaseId, LoadCase>,
) -> Option<Element<'a, Message>> {
    let state = model.state();
    let session = state.session.as_ref()?;
    let items = cases.iter_sorted().into_iter().map(|(id, case)| {
        list_item(
            case.name.clone(),
            session.selected == Some(id),
            move || Message::SelectCase(id),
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
        show = show.on_press(Message::Show);
    }
    Some(modal(
        "Deformed shape",
        (sizes::DEFORMED_DIALOG_WIDTH, sizes::DEFORMED_DIALOG_HEIGHT),
        body.width(Fill),
        show,
        || Message::Close,
    ))
}
