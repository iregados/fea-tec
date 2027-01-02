use std::fmt::Display;

use iced::widget::{column, row, space, text};
use iced::{Alignment, Element, Fill};

use crate::app::state::{LoadCaseId, LoadsState};
use crate::core::components::{button_group, list, list_item, modal, tab_selector, text_button};
use crate::core::theme::{colors, sizes, typography};
use crate::features::output::element_kind::ElementKind;
use crate::features::output::result_session::Session;

pub(super) struct ResultModal<'a, 'b, M, Opt, F> {
    pub(super) title: &'a str,
    pub(super) dimensions: (f32, f32),
    pub(super) session: &'a Session<Opt>,
    pub(super) cases: &'b LoadsState,
    pub(super) loading_label: &'a str,
    pub(super) extra_controls: Option<Element<'a, M>>,
    pub(super) on_select_case: F,
    pub(super) on_show: M,
    pub(super) on_close: M,
}

/// Renders the shared output dialog modal with optional extra controls above the load-case list.
pub(super) fn result_modal<'a, M: Clone + 'a, Opt>(
    config: ResultModal<'a, '_, M, Opt, impl Fn(LoadCaseId) -> M + 'a>,
) -> Element<'a, M> {
    let items = config.cases.iter_sorted().into_iter().map(|(id, case)| {
        let msg = (config.on_select_case)(id);
        list_item(
            case.name.clone(),
            config.session.selected == Some(id),
            move || msg.clone(),
            None,
        )
    });
    let heading = row![
        text("Load cases").size(typography::SUBTITLE),
        space::horizontal(),
        text(format!("{} available", config.cases.len()))
            .size(typography::SMALL)
            .style(colors::muted),
    ]
    .align_y(Alignment::Center);

    let mut body = column![].spacing(sizes::INSET);
    if let Some(controls) = config.extra_controls {
        body = body.push(controls);
    }
    body = body.push(heading).push(list(items, "No load cases available"));

    let status = if let Some(error) = &config.session.error {
        Some(text(error.clone()).size(typography::SMALL).style(colors::error))
    } else if config.session.loading {
        Some(text(config.loading_label).size(typography::SMALL).style(colors::muted))
    } else {
        None
    };
    if let Some(message) = status {
        body = body.push(message);
    }

    let mut show = text_button("Show");
    if config.session.selected.is_some() && !config.session.loading {
        show = show.on_press(config.on_show);
    }

    let on_close = config.on_close;
    modal(config.title, config.dimensions, body.width(Fill), show, move || on_close.clone())
}

pub(super) struct DiagramControls<M, C, I, F> {
    pub(super) active_kind: ElementKind,
    pub(super) loading: bool,
    pub(super) components: I,
    pub(super) selected_component: C,
    pub(super) component_summary: String,
    pub(super) on_switch_kind: M,
    pub(super) on_noop: M,
    pub(super) on_select_component: F,
}

/// Renders the element-kind tab selector and local component picker for diagram dialogs.
pub(super) fn diagram_controls<'a, M: Clone + 'a, C: Copy + PartialEq + Display + 'a>(
    config: DiagramControls<M, C, impl IntoIterator<Item = C>, impl Fn(C) -> M + 'a>,
) -> Element<'a, M> {
    let active_kind = config.active_kind;
    let loading = config.loading;
    let on_switch_kind = config.on_switch_kind;
    let on_noop = config.on_noop;
    let kind_selector = tab_selector(
        [ElementKind::Frames, ElementKind::Shells],
        Some(active_kind),
        move |kind| {
            if kind != active_kind && !loading {
                on_switch_kind.clone()
            } else {
                on_noop.clone()
            }
        },
    );
    let component = column![
        row![
            text("Local component").size(typography::SUBTITLE),
            space::horizontal(),
            text(config.component_summary)
                .size(typography::SMALL)
                .style(colors::muted),
        ]
        .align_y(Alignment::Center),
        button_group(config.components, Some(config.selected_component), config.on_select_component),
    ]
    .spacing(sizes::FIELD_GAP);

    column![kind_selector, component]
        .spacing(sizes::INSET)
        .into()
}
