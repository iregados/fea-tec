use iced::Element;

use super::super::{Message, ViewModel};
use crate::app::state::LoadsState;
use crate::app::state::ShellForceComponent::{F11, F12, F22, M11, M12, M22, V13, V23};
use crate::core::theme::sizes;
use crate::features::output::element_kind::ElementKind;
use crate::features::output::result_dialog::{DiagramControls, ResultModal, diagram_controls, result_modal};

/// Renders the shell diagram selection modal when the session is open.
pub(crate) fn view<'a>(model: &'a ViewModel, cases: &LoadsState) -> Option<Element<'a, Message>> {
    let session = model.state().session.as_ref()?;
    let controls = diagram_controls(DiagramControls {
        active_kind: ElementKind::Shells,
        loading: session.loading,
        components: [F11, F22, F12, M11, M22, M12, V13, V23],
        selected_component: session.option,
        component_summary: model.component_summary(session.option),
        on_switch_kind: Message::SwitchToFrame,
        on_noop: Message::SelectComponent(session.option),
        on_select_component: Message::SelectComponent,
    });
    Some(result_modal(ResultModal {
        title: "Element diagrams",
        dimensions: (sizes::DIAGRAM_DIALOG_WIDTH, sizes::DIAGRAM_DIALOG_HEIGHT),
        session,
        cases,
        loading_label: "Loading contour…",
        extra_controls: Some(controls),
        on_select_case: Message::SelectCase,
        on_show: Message::Show,
        on_close: Message::Close,
    }))
}
