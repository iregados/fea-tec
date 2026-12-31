use std::collections::BTreeMap;

use iced::Element;

use super::ModelState;
use super::super::super::super::domain::shell;
use super::super::super::{Message, ViewModel};
use crate::core::DefinitionAction;
use super::super::super::view_model::LoadEdits;
use crate::models::load::{LoadCaseId, ShellLoad};

pub(super) fn view<'a>(
    dark: bool,
    model: &'a ViewModel,
    data: &ModelState,
    edits: &BTreeMap<LoadCaseId, LoadEdits<3>>,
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
            base: shell::load_fields(&data.selection.shells, active),
            edits: edits.get(&active_case.id),
            labels: ShellLoad::labels,
            unit_hint: "Uniform area load [kN/m²]",
        },
        || Message::OpenDefinition(DefinitionAction::AddLoad),
        Message::SetShellCoord,
        Message::EditShellLoad,
    )
}
