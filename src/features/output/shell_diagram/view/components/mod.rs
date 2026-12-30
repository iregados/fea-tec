use iced::widget::{column, row, space, text};
use iced::{Alignment, Element, Fill};

use super::super::super::ElementKind;
use super::ViewModel;
use crate::core::components::{button_group, list, list_item, modal, tab_selector, text_button};
use crate::core::result_session::Output;
use crate::core::theme::{colors, sizes, typography};
use crate::models::{
    ProjectSnapshot,
    load::LoadCase,
    shell_force::{
        ShellForceComponent::{F11, F12, F22, M11, M12, M22, V13, V23},
        ShellForceView,
    },
};

pub(crate) fn view<'a>(
    model: &'a ViewModel,
    cases: &[LoadCase],
    snapshot: impl Fn() -> Option<(std::path::PathBuf, ProjectSnapshot)> + 'a,
    display: impl Fn(Output<ShellForceView>) + Clone + Send + 'static,
    on_switch_frames: impl Fn() + 'a,
) -> Option<Element<'a, ()>> {
    let state = model.state();
    let session = state.session.as_ref()?;
    let loading = session.loading;
    let kind_selector = tab_selector(
        [ElementKind::Frames, ElementKind::Shells],
        Some(ElementKind::Shells),
        move |kind| {
            if kind == ElementKind::Frames && !loading {
                on_switch_frames();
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
    let comp = session.option;
    let component = column![
        row![
            text("Local component").size(typography::SUBTITLE),
            space::horizontal(),
            text(format!("{} ({})", comp.name(), comp.unit()))
                .size(typography::SMALL)
                .style(colors::muted),
        ]
        .align_y(Alignment::Center),
        button_group(
            [F11, F22, F12, M11, M22, M12, V13, V23],
            Some(comp),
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
        Some(text("Loading contour…").size(typography::SMALL).style(colors::muted))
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
