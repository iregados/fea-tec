use crate::core::domain::output::forces::shell_force::component_name;
use crate::core::domain::output::forces::shell_force;
use iced::widget::{column, row, space, text};
use iced::{Alignment, Element, Fill};

use super::super::{Message, ViewModel};
use crate::core::components::{button_group, list, list_item, modal, tab_selector, text_button};
use crate::core::theme::{colors, sizes, typography};
use crate::features::output::element_kind::ElementKind;
use crate::models::{
    load::{LoadCase, LoadCaseId},
    output::forces::shell_force::ShellForceComponent::{F11, F12, F22, M11, M12, M22, V13, V23},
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
        Some(ElementKind::Shells),
        move |kind| {
            if kind == ElementKind::Frames && !loading {
                Message::SwitchToFrame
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
    let comp = session.option;
    let component = column![
        row![
            text("Local component").size(typography::SUBTITLE),
            space::horizontal(),
            text(format!("{} ({})", component_name(comp), shell_force::unit(comp)))
                .size(typography::SMALL)
                .style(colors::muted),
        ]
        .align_y(Alignment::Center),
        button_group(
            [F11, F22, F12, M11, M22, M12, V13, V23],
            Some(comp),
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
        Some(text("Loading contour…").size(typography::SMALL).style(colors::muted))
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
