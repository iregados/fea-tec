use iced::widget::{column, row, space, text};
use iced::{Alignment, Element, Fill};

use super::super::super::ElementKind;
use super::ViewModel;
use crate::core::components::{button_group, list, list_item, modal, tab_selector, text_button};
use crate::core::result_session::Output;
use crate::core::theme::{colors, sizes, typography};
use crate::models::{
    ProjectSnapshot,
    frame_force::{FrameForceComponent::{M2, M3, P, T, V2, V3}, FrameForceView},
    load::LoadCase,
};

pub(crate) fn view<'a>(
    model: &'a ViewModel,
    cases: &[LoadCase],
    snapshot: impl Fn() -> Option<(std::path::PathBuf, ProjectSnapshot)> + 'a,
    display: impl Fn(Output<FrameForceView>) + Clone + Send + 'static,
    on_switch_shells: impl Fn() + 'a,
) -> Option<Element<'a, ()>> {
    let state = model.state();
    let session = state.session.as_ref()?;
    let loading = session.loading;
    let kind_selector = tab_selector(
        [ElementKind::Frames, ElementKind::Shells],
        Some(ElementKind::Frames),
        move |kind| {
            if kind == ElementKind::Shells && !loading {
                on_switch_shells();
            }
        },
    );
    let items = cases.iter().map(|case| {
        let id = case.id;
        list_item(
            case.name.clone(),
            session.selected == Some(id),
            move || model.select_case(id),
            None,
        )
    });
    let component = column![
        row![
            text("Local component").size(typography::SUBTITLE),
            space::horizontal(),
            text(format!("{} ({})", session.option.name(), session.option.unit()))
                .size(typography::SMALL)
                .style(colors::muted),
        ]
        .align_y(Alignment::Center),
        button_group(
            [P, V2, V3, T, M2, M3],
            Some(session.option),
            move |c| model.select_component(c),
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
        show = show.on_press_with(move || {
            model.show(&snapshot, display.clone());
        });
    }
    Some(modal(
        "Element diagrams",
        (sizes::DIAGRAM_DIALOG_WIDTH, sizes::DIAGRAM_DIALOG_HEIGHT),
        body.width(Fill),
        show,
        || model.close(),
    ))
}
