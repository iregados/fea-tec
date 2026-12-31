use std::collections::BTreeMap;

use iced::Element;

use super::ModelState;
use super::super::super::super::domain::node;
use super::super::super::{Message, ViewModel};
use crate::core::DefinitionAction;
use super::super::super::view_model::LoadEdits;
use crate::models::load::{LoadCaseId, NodeLoad};

pub(super) fn view<'a>(
    dark: bool,
    model: &'a ViewModel,
    data: &ModelState,
    edits: &BTreeMap<LoadCaseId, LoadEdits<6>>,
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
            base: node::load_fields(&data.selection.nodes, active),
            edits: edits.get(&active_case.id),
            labels: NodeLoad::labels,
            unit_hint: "Forces [kN] · Moments [kN·m]",
        },
        || Message::OpenDefinition(DefinitionAction::AddLoad),
        Message::SetNodeCoord,
        Message::EditNodeLoad,
    )
}
