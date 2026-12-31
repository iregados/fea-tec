use crate::core::domain::geometry::shell::corner_ids;
use iced::Element;
use iced::widget::column;

use super::super::super::super::domain::{SelectionValue, shell};
use super::super::super::view_model::{NamedOption, PropertiesDraft};
use super::super::definition_field;
use super::{Message, ModelState, ViewModel};
use crate::core::DefinitionAction;
use crate::core::components::{accordion, field, input};
use crate::core::theme::sizes;
use crate::models::state::GeometryState;

pub(super) fn view<'a>(
    dark: bool,
    _model: &'a ViewModel,
    geometry: &GeometryState,
    data: &ModelState,
    draft: &PropertiesDraft,
) -> Element<'a, Message> {
    let ids = &data.selection.shells[..];
    let properties = &data.assignments.shell_assignments;
    let shells = &geometry.shells;
    let edits = &draft.edits;
    let mut body = column![].spacing(sizes::FIELD_GAP);
    if let &[i] = ids
        && let Some(shell) = shells.get(i)
    {
        let nodes = &geometry.nodes;
        let corners = corner_ids(&shell.nodes).iter()
            .filter_map(|&id| nodes.get(id).map(|n| n.label.as_str()))
            .collect::<Vec<_>>().join(" → ");
        let mut label = input("Label", edits.label.as_deref().unwrap_or(&shell.label));
        if data.selection.nodes.is_empty() && data.selection.frames.is_empty() {
            label = label.on_input(Message::EditLabel);
        }
        body = body.push(accordion(
            "Geometry",
            !draft.shell_geometry_collapsed,
            || Message::ToggleShellGeometry,
            column![field("Label", label), field("Shell corners", input("—", &corners))]
                .spacing(sizes::FIELD_GAP),
        ));
    }

    let mut materials = vec![NamedOption { id: None, name: "None".into() }];
    materials.extend(super::super::materials(data).into_iter().map(|m| NamedOption {
        id: Some(m.id), name: m.name,
    }));
    let material = edits.shell_material.or_else(|| match shell::material(ids, properties) {
        SelectionValue::None => Some(None),
        SelectionValue::Same(id) => Some(Some(id)),
        SelectionValue::Mixed => None,
    });
    let sections = &data.definitions.shell_sections;
    let mut choices = vec![NamedOption { id: None, name: "None".into() }];
    choices.extend(sections.iter_sorted().into_iter().map(|(id, s)| NamedOption {
        id: Some(id), name: s.name.clone(),
    }));
    let section = edits.shell_section.or_else(|| {
        match shell::section(ids, properties) {
            SelectionValue::None => Some(None),
            SelectionValue::Same(id) => Some(Some(id)),
            SelectionValue::Mixed => None,
        }
    });
    let (value, hint) = match section {
        Some(Some(id)) => (
            sections.get(id).map(|s| s.thickness.to_string()), "—",
        ),
        Some(None) => (None, "—"),
        None => match shell::thickness(ids, properties, sections) {
            SelectionValue::Same(m) => (Some(m.to_string()), "—"),
            SelectionValue::Mixed => (None, "Mixed"),
            SelectionValue::None => (None, "—"),
        },
    };
    let thickness = input(hint, value.as_deref().unwrap_or_default());
    let assignments = column![
        definition_field(
            dark, "Material", &materials, material, "Mixed",
            Message::EditShellMaterial,
            || Message::OpenDefinition(DefinitionAction::AddMaterial),
        ),
        definition_field(
            dark, "Shell section", &choices, section, "Mixed",
            Message::EditShellSection,
            || Message::OpenDefinition(DefinitionAction::AddShellSection),
        ),
        field("Thickness [m]", thickness),
    ].spacing(sizes::FIELD_GAP);
    body.push(accordion(
        "Assignments",
        !draft.shell_assignment_collapsed,
        || Message::ToggleShellAssignment,
        assignments,
    )).into()
}
