use iced::Element;
use iced::widget::column;

use super::super::super::super::domain::{
    SelectionValue, common_property, common_shell_material, common_shell_section,
};
use super::super::super::view_model::{NamedOption, PropertiesDraft};
use super::super::definition_field;
use super::{DefinitionAction, PropertiesSnapshot, ViewModel};
use crate::core::components::{accordion, field, input};
use crate::core::theme::sizes;
use crate::models::geometry::Geometry;

pub(super) fn view<'a>(
    dark: bool,
    model: &'a ViewModel,
    geometry: &Geometry,
    data: &PropertiesSnapshot,
    draft: &PropertiesDraft,
    on_define: impl Fn(DefinitionAction) + Copy + 'a,
) -> Element<'a, ()> {
    let ids = data.selected_shells.as_slice();
    let shells = geometry.shells.lock_ref();
    let edits = &draft.edits;
    let mut body = column![].spacing(sizes::FIELD_GAP);
    if let &[i] = ids {
        let shell = &shells[i];
        let nodes = geometry.nodes.lock_ref();
        let corners = shell.nodes.indices().iter()
            .map(|&id| nodes[id].label.as_str()).collect::<Vec<_>>().join(" → ");
        let mut label = input("Label", edits.label.as_deref().unwrap_or(&shell.label));
        if data.selected_nodes.is_empty() && data.selected_frames.is_empty() {
            label = label.on_input(move |value| model.edit_label(value));
        }
        body = body.push(accordion(
            "Geometry",
            !draft.shell_geometry_collapsed,
            move || model.toggle_shell_geometry(),
            column![field("Label", label), field("Shell corners", input("—", &corners))]
                .spacing(sizes::FIELD_GAP),
        ));
    }

    let mut materials = vec![NamedOption { id: None, name: "None".into() }];
    materials.extend(data.materials.iter().map(|m| NamedOption {
        id: Some(m.id), name: m.name.clone(),
    }));
    let material = edits.shell_material.or_else(|| match common_shell_material(ids, &data.shell_properties) {
        SelectionValue::None => Some(None),
        SelectionValue::Same(id) => Some(Some(id)),
        SelectionValue::Mixed => None,
    });
    let sections = data.shell_sections.lock_ref();
    let mut choices = vec![NamedOption { id: None, name: "None".into() }];
    choices.extend(sections.iter().map(|s| NamedOption {
        id: Some(s.id), name: s.name.clone(),
    }));
    let section = edits.shell_section.or_else(|| {
        match common_shell_section(ids, &data.shell_properties) {
            SelectionValue::None => Some(None),
            SelectionValue::Same(id) => Some(Some(id)),
            SelectionValue::Mixed => None,
        }
    });
    let (value, hint) = match section {
        Some(Some(id)) => (
            sections.iter().find(|s| s.id == id).map(|s| s.thickness_m().to_string()), "—",
        ),
        Some(None) => (None, "—"),
        None => match common_property(ids, |i| {
            let id = data.shell_properties.get(&i)?.section?;
            sections.iter().find(|s| s.id == id).map(|s| s.thickness_m())
        }) {
            SelectionValue::Same(m) => (Some(m.to_string()), "—"),
            SelectionValue::Mixed => (None, "Mixed"),
            SelectionValue::None => (None, "—"),
        },
    };
    let thickness = input(hint, value.as_deref().unwrap_or_default());
    let assignments = column![
        definition_field(
            dark, "Material", &materials, material, "Mixed",
            move |id| model.edit_shell_material(id),
            move || on_define(DefinitionAction::AddMaterial),
        ),
        definition_field(
            dark, "Shell section", &choices, section, "Mixed",
            move |id| model.edit_shell_section(id),
            move || on_define(DefinitionAction::AddShellSection),
        ),
        field("Thickness [m]", thickness),
    ].spacing(sizes::FIELD_GAP);
    body.push(accordion(
        "Assignments",
        !draft.shell_assignment_collapsed,
        move || model.toggle_shell_assignment(),
        assignments,
    )).into()
}
