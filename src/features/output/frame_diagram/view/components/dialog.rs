use crate::core::domain::output::forces::frame_force::component_name;
use crate::core::domain::output::forces::frame_force;
use iced::widget::{column, row, space, text};
use iced::{Alignment, Element, Fill};

use super::super::{Message, ViewModel};
use crate::core::components::{button_group, list, list_item, modal, tab_selector, text_button};
use crate::core::theme::{colors, sizes, typography};
use crate::features::output::element_kind::ElementKind;
use crate::models::{
    output::forces::frame_force::FrameForceComponent::{M2, M3, P, T, V2, V3},
    load::{LoadCase, LoadCaseId},
    utils::EntityStore,
};

pub(crate) fn view<'a>(
    model: &'a ViewModel,
    cases: &EntityStore<LoadCaseId, LoadCase>,
) -> Option<Element<'a, Message>> {
    let state = model.state();
    let session = state.session.as_ref()?;
    let loading = session.loading;
    let kind_selector = tab_selector(
        [ElementKind::Frames, ElementKind::Shells],
        Some(ElementKind::Frames),
        move |kind| {
            if kind == ElementKind::Shells && !loading {
                Message::SwitchToShell
            } else {
                Message::SelectComponent(session.option)
            }
        },
    );
    let items = cases.iter_sorted().into_iter().map(|(id, case)| {
        list_item(
            case.name.clone(),
            session.selected == Some(id),
            move || Message::SelectCase(id),
            None,
        )
    });
    let component = column![
        row![
            text("Local component").size(typography::SUBTITLE),
            space::horizontal(),
            text(format!("{} ({})", component_name(session.option), frame_force::unit(session.option)))
                .size(typography::SMALL)
                .style(colors::muted),
        ]
        .align_y(Alignment::Center),
        button_group(
            [P, V2, V3, T, M2, M3],
            Some(session.option),
            Message::SelectComponent,
        ),
    ]
    .spacing(sizes::FIELD_GAP);
    let heading = row![
        text("Load cases").size(typography::SUBTITLE),
        space::horizontal(),
        text(format!("{} available", cases.len()))
            .size(typography::SMALL)
            .style(colors::muted),
    ]
    .align_y(Alignment::Center);
    let mut body = column![
        kind_selector,
        component,
        heading,
        list(items, "No load cases available"),
    ]
    .spacing(sizes::INSET);
    let status = if let Some(error) = &session.error {
        Some(text(error.clone()).size(typography::SMALL).style(colors::error))
    } else if session.loading {
        Some(text("Loading diagram…").size(typography::SMALL).style(colors::muted))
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
        "Element diagrams",
        (sizes::DIAGRAM_DIALOG_WIDTH, sizes::DIAGRAM_DIALOG_HEIGHT),
        body.width(Fill),
        show,
        || Message::Close,
    ))
}
