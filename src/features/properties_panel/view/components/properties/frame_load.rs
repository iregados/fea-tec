use iced::Element;

use super::ModelState;
use super::super::super::super::domain::frame;
use super::super::super::{Message, ViewModel};
use crate::core::DefinitionAction;
use super::super::super::view_model::LoadEdits;
use crate::app::state::FrameLoad;

pub(super) fn view<'a>(
    dark: bool,
    model: &'a ViewModel,
    data: &ModelState,
    edits: Option<&LoadEdits<3>>,
) -> Element<'a, Message> {
    let loads = &data.assignments.loads;
    let active_case = model.active_case(loads);
    let active = Some(active_case);
    super::load::view(
        model,
        super::load::LoadFormSpec {
            dark,
            case_options: super::load::case_options(loads),
            active_case: active,
            base: frame::load_fields(&data.selection.frames, active),
            edits,
            labels: FrameLoad::labels,
            unit_hint: "Uniform load [kN/m]",
        },
        || Message::OpenDefinition(DefinitionAction::AddLoad),
        Message::SetFrameCoord,
        Message::EditFrameLoad,
    )
}
