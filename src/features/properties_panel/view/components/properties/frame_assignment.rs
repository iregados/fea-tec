use iced::widget::column;
use iced::Element;

use super::ModelState;
use super::super::super::super::domain::{SelectionValue, frame};
use super::super::super::{Message, ViewModel};
use crate::core::DefinitionAction;
use super::super::super::view_model::{Edits, NamedOption};
use crate::core::components::{field, input};
use crate::core::theme::sizes;
use crate::models::geometry::{Frame, FrameId};
use crate::models::utils::EntityStore;

pub(super) fn view<'a>(
    dark: bool,
    _model: &'a ViewModel,
    geo_frames: &EntityStore<FrameId, Frame>,
    data: &ModelState,
    edits: &Edits,
) -> Element<'a, Message> {
    let nodes = &data.selection.nodes[..];
    let frames = &data.selection.frames[..];
    let properties = &data.assignments.frame_assignments;
    let mut assign_form = column![].spacing(sizes::FIELD_GAP);
    if let ([], [i], []) = (nodes, frames, data.selection.shells.as_slice())
        && let Some(frame) = geo_frames.get(*i)
    {
        let label = &frame.label;
        assign_form = assign_form.push(
            field(
                "Label",
                input("Label", edits.label.as_deref().unwrap_or(label))
                    .on_input(Message::EditLabel),
            ),
        );
    }
    assign_form = assign_form
        .push(frame_property_row(
            PropertyRowSpec {
                dark,
                label: "Material",
                common: frame::material(frames, properties),
                items: &super::super::materials(data),
                edit: edits.frame_material,
                empty_hint: "No materials",
                placeholder_default: "Select material",
            },
            Message::EditFrameMaterial,
            || Message::OpenDefinition(DefinitionAction::AddMaterial),
        ))
        .push(frame_property_row(
            PropertyRowSpec {
                dark,
                label: "Section",
                common: frame::section(frames, properties),
                items: &super::super::frame_sections(data),
                edit: edits.frame_section,
                empty_hint: "No sections",
                placeholder_default: "Select section",
            },
            Message::EditFrameSection,
            || Message::OpenDefinition(DefinitionAction::AddFrameSection),
        ));
    assign_form.into()
}

struct PropertyRowSpec<'a, Id> {
    dark: bool,
    label: &'static str,
    common: SelectionValue<Id>,
    items: &'a [NamedOption<Id>],
    edit: Option<Id>,
    empty_hint: &'static str,
    placeholder_default: &'static str,
}

fn frame_property_row<'a, Id: Copy + PartialEq + 'a>(
    spec: PropertyRowSpec<'_, Id>,
    on_select: impl Fn(Id) -> Message + 'a,
    on_add: impl Fn() -> Message + 'a,
) -> Element<'a, Message> {
    let PropertyRowSpec {
        dark,
        label,
        common,
        items,
        edit,
        empty_hint,
        placeholder_default,
    } = spec;
    let (selected, placeholder) = match (edit, common) {
        (Some(id), _) | (None, SelectionValue::Same(id)) => (Some(id), placeholder_default),
        (None, SelectionValue::Mixed) => (None, "Mixed"),
        (None, SelectionValue::None) => (None, placeholder_default),
    };
    super::super::definition_field(
        dark,
        label,
        items,
        selected,
        if items.is_empty() { empty_hint } else { placeholder },
        on_select,
        on_add,
    )
}
