use iced::widget::{column, container, text};
use iced::{Element, Fill};

use super::super::view_model::NamedOption;
use super::{Message, ViewModel, definition_field};
use crate::core::DefinitionAction;
use crate::core::components::{field, input, text_button};
use crate::core::theme::{colors, sizes, typography};
use crate::models::geometry::{NodeId, PendingFrame, PendingNode, PendingShell};
use crate::models::state::Nodes;
use crate::models::definitions::material::MaterialId;
use crate::models::definitions::frame_section::FrameSectionId;

pub(super) fn frame<'a>(
    dark: bool,
    model: &'a ViewModel,
    nodes: &Nodes,
    pending: &PendingFrame,
    hovered: Option<NodeId>,
    (materials, sections): (&[NamedOption<MaterialId>], &[NamedOption<FrameSectionId>]),
) -> Element<'a, Message> {
    let content = column![].spacing(sizes::FIELD_GAP);
    let label = |id: Option<NodeId>| id.and_then(|i| nodes.get(i)).map_or("—", |n| n.label.as_str());
    let start = pending.start.or(hovered);
    let end = pending.start.and(hovered);
    let hint = if nodes.len() < 2 {
        "Create at least two nodes first."
    } else if pending.start.is_some() {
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
            move |id| Message::SetDefaultFrameMaterial(Some(id)),
            || Message::OpenDefinition(DefinitionAction::AddMaterial),
        ))
        .push(definition_field(
            dark,
            "Default section",
            sections,
            default_section,
            "None",
            move |id| Message::SetDefaultFrameSection(Some(id)),
            || Message::OpenDefinition(DefinitionAction::AddFrameSection),
        ));
    if let Some(error) = pending.error {
        content = content.push(text(error).size(typography::SMALL).style(colors::error));
    }
    content.into()
}

pub(super) fn shell<'a>(
    dark: bool,
    model: &'a ViewModel,
    nodes: &Nodes,
    pending: &PendingShell,
    materials: &[NamedOption<MaterialId>],
    sections: &crate::models::definitions::shell_section::ShellSectionLibrary,
) -> Element<'a, Message> {
    let corners = pending.corners.iter()
        .filter_map(|&i| nodes.get(i).map(|n| n.label.as_str()))
        .collect::<Vec<_>>()
        .join(" → ");
    let hint = if nodes.len() < 3 {
        "Create at least three nodes first."
    } else if pending.corners.len() == 3 {
        "Click the first node to close a triangle or a fourth node to finish a quad."
    } else {
        "Pick three nodes in perimeter order."
    };
    let (material, selected) = model.shell_defaults();
    let mut options = vec![NamedOption { id: None, name: "None".into() }];
    options.extend(sections.iter_sorted().into_iter().map(|(id, s)| NamedOption { id: Some(id), name: s.name.clone() }));
    let mut body = column![
        definition_field(
            dark, "Default section", &options, Some(selected), "None",
            Message::SetDefaultShellSection,
            || Message::OpenDefinition(DefinitionAction::AddShellSection),
        ),
        definition_field(
            dark, "Default material", materials, material, "None",
            Message::SetDefaultShellMaterial,
            || Message::OpenDefinition(DefinitionAction::AddMaterial),
        ),
        field("Shell corners", input("—", &corners)),
        text(hint).size(typography::SMALL).style(colors::muted),
        text("Right-click to restart. Esc to finish.").size(typography::SMALL).style(colors::muted),
    ].spacing(sizes::FIELD_GAP);
    if let Some(error) = pending.error {
        body = body.push(text(error).size(typography::SMALL).style(colors::error));
    }
    body.into()
}

pub(super) fn node<'a>(
    _model: &'a ViewModel,
    pending: &PendingNode,
    world: Option<[f64; 3]>,
) -> Element<'a, Message> {
    // Preview the pick without replacing a partially typed XYZ triplet.
    let preview = world
        .filter(|_| pending.fields.iter().all(String::is_empty));
    let fields = pending.fields.each_ref().map(|field| Some(field.as_str()));
    let coordinates = super::coordinate_fields(fields, preview, Message::EditNodeCoord);
    let error = pending.error;
    let action = text_button("Add node").on_press(Message::SubmitNode);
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
