use iced::Element;

use super::super::{Message, ViewModel};
use crate::app::state::LoadsState;
use crate::core::theme::sizes;
use crate::features::output::result_dialog::{ResultModal, result_modal};

/// Renders the deformed shape selection modal when the session is open.
pub(crate) fn view<'a>(model: &'a ViewModel, cases: &LoadsState) -> Option<Element<'a, Message>> {
    let session = model.state().session.as_ref()?;
    Some(result_modal(ResultModal {
        title: "Deformed shape",
        dimensions: (sizes::DEFORMED_DIALOG_WIDTH, sizes::DEFORMED_DIALOG_HEIGHT),
        session,
        cases,
        loading_label: "Loading deformed shape…",
        extra_controls: None,
        on_select_case: Message::SelectCase,
        on_show: Message::Show,
        on_close: Message::Close,
    }))
}
