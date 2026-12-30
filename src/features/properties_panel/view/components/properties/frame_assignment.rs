use iced::widget::column;
use iced::Element;

use super::PropertiesSnapshot;
use super::super::super::super::domain::{
    SelectionValue, common_frame_material, common_frame_section,
};
use super::super::super::{DefinitionAction, ViewModel};
use super::super::super::view_model::{Edits, NamedOption};
use crate::core::components::{field, input};
use crate::core::theme::sizes;
use crate::models::geometry::Frame;

pub(super) fn view<'a>(
    dark: bool,
    model: &'a ViewModel,
    geo_frames: &[Frame],
    data: &PropertiesSnapshot,
    edits: &Edits,
    on_define: impl Fn(DefinitionAction) + Copy + 'a,
) -> Element<'a, ()> {
    let nodes = data.selected_nodes.as_slice();
    let frames = data.selected_frames.as_slice();
    let mut assign_form = column![].spacing(sizes::FIELD_GAP);
    if let ([], [i], []) = (nodes, frames, data.selected_shells.as_slice()) {
        let label = &geo_frames[*i].label;
        assign_form = assign_form.push(
            field(
                "Label",
                input("Label", edits.label.as_deref().unwrap_or(label))
                    .on_input(move |value| model.edit_label(value)),
            ),
        );
    }
    assign_form = assign_form
        .push(frame_property_row(
            PropertyRowSpec {
                dark,
                label: "Material",
                common: common_frame_material(frames, &data.frame_properties),
                items: &data.materials,
                edit: edits.frame_material,
                empty_hint: "No materials",
                placeholder_default: "Select material",
            },
            |id| model.edit_frame_material(id),
            move || on_define(DefinitionAction::AddMaterial),
        ))
        .push(frame_property_row(
            PropertyRowSpec {
                dark,
                label: "Section",
                common: common_frame_section(frames, &data.frame_properties),
                items: &data.frame_sections,
                edit: edits.frame_section,
                empty_hint: "No sections",
                placeholder_default: "Select section",
            },
            |id| model.edit_frame_section(id),
            move || on_define(DefinitionAction::AddFrameSection),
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
    on_select: impl Fn(Id) + 'a,
    on_add: impl Fn() + 'a,
) -> Element<'a, ()> {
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
