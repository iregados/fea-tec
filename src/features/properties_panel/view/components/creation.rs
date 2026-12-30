use futures_signals::signal::ReadOnlyMutable;
use iced::widget::{column, container, text};
use iced::{Element, Fill};

use super::super::view_model::NamedOption;
use super::{DefinitionAction, ViewModel, definition_field};
use crate::core::components::{field, input, text_button};
use crate::core::theme::{colors, sizes, typography};
use crate::models::geometry::{Draft, Geometry};
use crate::models::material::MaterialId;
use crate::models::frame_section::FrameSectionId;

pub(super) fn frame<'a>(
    dark: bool,
    model: &'a ViewModel,
    geometry: &Geometry,
    signal: &ReadOnlyMutable<Draft>,
    materials: &[NamedOption<MaterialId>],
    sections: &[NamedOption<FrameSectionId>],
    on_define: impl Fn(DefinitionAction) + Copy + 'a,
) -> Element<'a, ()> {
    let content = column![].spacing(sizes::FIELD_GAP);
    let draft = signal.lock_ref();
    let hovered = draft.cursor.and_then(|pick| pick.node);
    let nodes = geometry.nodes.lock_ref();
    let label = |id: Option<usize>| id.map_or("—", |i| nodes[i].label.as_str());
    let start = draft.frame_start.or(hovered);
    let end = draft.frame_start.and(hovered);
    let hint = if nodes.len() < 2 {
        "Create at least two nodes first."
    } else if draft.frame_start.is_some() {
        "Click the next node to add a frame. Right-click to start a new line, or Esc to finish."
    } else {
        "Click the start node."
    };
    let (default_material, default_section) = model.frame_defaults();
    let mut content = content
        .push(field("Start node", input("—", label(start))))
        .push(field("End node", input("—", label(end))))
        .push(text(hint).size(typography::SMALL).style(colors::muted))
        .push(definition_field(
            dark,
            "Default material",
            materials,
            default_material,
            "None",
            move |id| model.set_default_frame_material(Some(id)),
            move || on_define(DefinitionAction::AddMaterial),
        ))
        .push(definition_field(
            dark,
            "Default section",
            sections,
            default_section,
            "None",
            move |id| model.set_default_frame_section(Some(id)),
            move || on_define(DefinitionAction::AddFrameSection),
        ));
    if let Some(error) = draft.frame_error {
        content = content.push(text(error).size(typography::SMALL).style(colors::error));
    }
    content.into()
}

pub(super) fn shell<'a>(
    dark: bool,
    model: &'a ViewModel,
    geometry: &Geometry,
    signal: &ReadOnlyMutable<Draft>,
    materials: &[NamedOption<MaterialId>],
    sections: &crate::models::shell_section::ShellSectionLibrary,
    on_define: impl Fn(DefinitionAction) + Copy + 'a,
) -> Element<'a, ()> {
    let draft = signal.lock_ref();
    let nodes = geometry.nodes.lock_ref();
    let corners = draft.shell_corners.iter()
        .map(|&i| nodes[i].label.as_str()).collect::<Vec<_>>().join(" → ");
    let hint = if nodes.len() < 3 {
        "Create at least three nodes first."
    } else if draft.shell_corners.len() == 3 {
        "Click the first node to close a triangle or a fourth node to finish a quad."
    } else {
        "Pick three nodes in perimeter order."
    };
    let (material, selected) = model.shell_defaults();
    let mut options = vec![NamedOption { id: None, name: "None".into() }];
    options.extend(sections.iter().map(|s| NamedOption { id: Some(s.id), name: s.name.clone() }));
    let mut body = column![
        definition_field(
            dark, "Default section", &options, Some(selected), "None",
            |id| model.set_default_shell_section(id),
            move || on_define(DefinitionAction::AddShellSection),
        ),
        definition_field(
            dark, "Default material", materials, material, "None",
            |id| model.set_default_shell_material(id),
            move || on_define(DefinitionAction::AddMaterial),
        ),
        field("Shell corners", input("—", &corners)),
        text(hint).size(typography::SMALL).style(colors::muted),
        text("Right-click to restart. Esc to finish.").size(typography::SMALL).style(colors::muted),
    ].spacing(sizes::FIELD_GAP);
    if let Some(error) = draft.shell_error {
        body = body.push(text(error).size(typography::SMALL).style(colors::error));
    }
    body.into()
}

pub(super) fn node<'a>(
    model: &'a ViewModel,
    signal: ReadOnlyMutable<Draft>,
    edit: impl Fn(usize, String) + Copy + 'a,
    add: impl Fn(Result<[f64; 3], &'static str>) + 'a,
) -> Element<'a, ()> {
    let draft = signal.lock_ref();
    // Preview the pick without replacing a partially typed XYZ triplet.
    let preview = draft.cursor.and_then(|pick| pick.world)
        .filter(|_| draft.fields.iter().all(String::is_empty));
    let fields = draft.fields.each_ref().map(|field| Some(field.as_str()));
    let coordinates = super::coordinate_fields(fields, preview, edit);
    let error = draft.error;
    drop(draft);
    let action = text_button("Add node").on_press_with(move || model.submit(&signal, &add));
    let mut body = column![
        field("Coordinates", coordinates),
        container(action).align_right(Fill),
    ]
    .spacing(sizes::FIELD_GAP);
    if let Some(error) = error {
        body = body.push(text(error).size(typography::SMALL).style(colors::error));
    }
    body.push(
        text("Or click in the view at Z = 0 with Orbit and Pan off.")
            .size(typography::SMALL)
            .style(colors::muted),
    )
    .into()
}
