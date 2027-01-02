use iced::Element;

use super::super::{Message, ViewModel};
use crate::app::state::FrameForceComponent::{M2, M3, P, T, V2, V3};
use crate::app::state::LoadsState;
use crate::core::theme::sizes;
use crate::features::output::element_kind::ElementKind;
use crate::features::output::result_dialog::{DiagramControls, ResultModal, diagram_controls, result_modal};

/// Renders the frame diagram selection modal when the session is open.
pub(crate) fn view<'a>(model: &'a ViewModel, cases: &LoadsState) -> Option<Element<'a, Message>> {
    let session = model.state().session.as_ref()?;
    let controls = diagram_controls(DiagramControls {
        active_kind: ElementKind::Frames,
        loading: session.loading,
        components: [P, V2, V3, T, M2, M3],
        selected_component: session.option,
        component_summary: model.component_summary(session.option),
        on_switch_kind: Message::SwitchToShell,
        on_noop: Message::SelectComponent(session.option),
        on_select_component: Message::SelectComponent,
    });
    Some(result_modal(ResultModal {
        title: "Element diagrams",
        dimensions: (sizes::DIAGRAM_DIALOG_WIDTH, sizes::DIAGRAM_DIALOG_HEIGHT),
        session,
        cases,
        loading_label: "Loading diagram…",
        extra_controls: Some(controls),
        on_select_case: Message::SelectCase,
        on_show: Message::Show,
        on_close: Message::Close,
    }))
}
