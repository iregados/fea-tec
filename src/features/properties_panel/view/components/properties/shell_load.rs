use std::collections::BTreeMap;

use iced::Element;

use super::PropertiesSnapshot;
use super::super::super::super::domain::common_shell_load_fields;
use super::super::super::{DefinitionAction, ViewModel};
use super::super::super::view_model::LoadEdits;
use crate::models::load::{CoordSystem, LoadCase, LoadCaseId};

pub(super) fn view<'a>(
    dark: bool,
    model: &'a ViewModel,
    data: &PropertiesSnapshot,
    active_case: &LoadCase,
    edits: &BTreeMap<LoadCaseId, LoadEdits<3>>,
    on_define: impl Fn(DefinitionAction) + Copy + 'a,
) -> Element<'a, ()> {
    let active = Some(active_case);
    super::load::view(
        model,
        super::load::LoadFormSpec {
            dark,
            case_options: super::load::case_options(&data.loads),
            active_case: active,
            base: common_shell_load_fields(&data.selected_shells, active),
            edits: edits.get(&active_case.id),
            labels: CoordSystem::shell_labels,
            unit_hint: "Uniform area load [kN/m²]",
        },
        move || on_define(DefinitionAction::AddLoad),
        ViewModel::set_shell_coord,
        ViewModel::edit_shell_load,
    )
}
