mod creation;
mod properties;

use std::collections::BTreeMap;
use std::sync::Arc;

use futures_signals::signal::ReadOnlyMutable;
use iced::widget::{column, container};
use iced::{Element, Fill};

use super::view_model::NamedOption;
use super::{DefinitionAction, PropertyPatch, ViewModel};
use crate::core::components::{panel, scrollable};
use crate::core::theme::sizes;
use crate::models::frame_property::FrameProperty;
use crate::models::geometry::Geometry;
use crate::models::load::LoadState;
use crate::models::material::Material;
use crate::models::restraint::RestraintMap;
use crate::models::frame_section::FrameSection;
use crate::models::selection::SelectionModel;
use crate::models::shell_property::ShellProperty;

#[derive(Clone, Copy)]
pub(crate) enum Creation {
    Node,
    Frame,
    Shell,
}

pub(crate) struct PropertiesInput {
    pub(crate) selection: SelectionModel,
    pub(crate) restraints: ReadOnlyMutable<Arc<RestraintMap>>,
    pub(crate) frame_properties: ReadOnlyMutable<BTreeMap<usize, FrameProperty>>,
    pub(crate) shell_properties: ReadOnlyMutable<BTreeMap<usize, ShellProperty>>,
    pub(crate) loads: ReadOnlyMutable<LoadState>,
    pub(crate) materials: ReadOnlyMutable<Vec<Material>>,
    pub(crate) frame_sections: ReadOnlyMutable<Vec<FrameSection>>,
    pub(crate) shell_sections: ReadOnlyMutable<crate::models::shell_section::ShellSectionLibrary>,
}

impl PropertiesInput {
    fn snapshot(&self) -> properties::PropertiesSnapshot {
        properties::PropertiesSnapshot {
            selected_nodes: self.selection.nodes.get_cloned(),
            selected_frames: self.selection.frames.get_cloned(),
            selected_shells: self.selection.shells.get_cloned(),
            shell_sections: self.shell_sections.clone(),
            restraints: self.restraints.get_cloned(),
            frame_properties: self.frame_properties.get_cloned(),
            shell_properties: self.shell_properties.get_cloned(),
            loads: self.loads.get_cloned(),
            materials: self
                .materials
                .lock_ref()
                .iter()
                .map(|m| NamedOption { id: m.id, name: m.name.clone() })
                .collect(),
            frame_sections: self
                .frame_sections
                .lock_ref()
                .iter()
                .map(|s| NamedOption { id: s.id, name: s.name.clone() })
                .collect(),
        }
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "The shell supplies independent tool inputs and typed callbacks to this stateless view"
)]
pub(crate) fn view<'a>(
    dark: bool,
    model: &'a ViewModel,
    geometry: Geometry,
    creation: Option<Creation>,
    tool_form: Option<Element<'a, ()>>,
    data: PropertiesInput,
    on_property: impl Fn(PropertyPatch) -> Result<(), &'static str> + 'a,
    on_define: impl Fn(DefinitionAction) + Copy + 'a,
    edit: impl Fn(usize, String) + Copy + 'a,
    add: impl Fn(Result<[f64; 3], &'static str>) + 'a,
) -> Element<'a, ()> {
    let signal = &data.selection.draft;
    let content: Element<'a, ()> = if let Some(Creation::Node) = creation {
        form(creation::node(model, signal.clone(), edit, add))
    } else if let Some(element) = creation {
        let materials: Vec<_> = data
            .materials
            .lock_ref()
            .iter()
            .map(|m| NamedOption { id: m.id, name: m.name.clone() })
            .collect();
        if matches!(element, Creation::Shell) {
            form(creation::shell(
                dark, model, &geometry, signal, &materials, &data.shell_sections.lock_ref(), on_define,
            ))
        } else {
            let sections: Vec<_> = data
                .frame_sections
                .lock_ref()
                .iter()
                .map(|s| NamedOption { id: s.id, name: s.name.clone() })
                .collect();
            form(creation::frame(dark, model, &geometry, signal, &materials, &sections, on_define))
        }
    } else if let Some(content) = tool_form {
        form(content)
    } else {
        let snapshot = data.snapshot();
        properties::view(dark, model, &geometry, &snapshot, on_property, on_define)
    };
    panel(content).height(Fill).width(Fill).into()
}

fn form(content: Element<'_, ()>) -> Element<'_, ()> {
    container(scrollable(container(content).padding(sizes::INSET)).height(Fill))
        .padding(sizes::SIDEBAR_PADDING)
        .height(Fill)
        .width(Fill)
        .into()
}

fn coordinate_fields<'a>(
    fields: [Option<&str>; 3],
    preview: Option<[f64; 3]>,
    edit: impl Fn(usize, String) + Copy + 'a,
) -> iced::widget::Column<'a, ()> {
    use crate::core::components::{component_field, input};

    let mut form = column![].spacing(sizes::FIELD_GAP);
    for (axis, label) in ["X", "Y", "Z"].into_iter().enumerate() {
        let hint = preview.map(|xyz| format!("{:.3}", xyz[axis]));
        let placeholder = hint.as_deref().unwrap_or(if fields[axis].is_none() { "Mixed" } else { "0" });
        form = form.push(component_field(
            label,
            sizes::AXIS_LABEL_WIDTH,
            input(placeholder, fields[axis].unwrap_or_default())
                .on_input(move |value| edit(axis, value)),
        ));
    }
    form
}

fn definition_field<'a, Id: Copy + PartialEq + 'a>(
    dark: bool,
    label: &'static str,
    items: &[NamedOption<Id>],
    selected: Option<Id>,
    placeholder: &'static str,
    on_select: impl Fn(Id) + 'a,
    on_add: impl Fn() + 'a,
) -> Element<'a, ()> {
    use crate::core::components::{dropdown, input};
    let control = if items.is_empty() {
        input(placeholder, "").into()
    } else {
        let selected = selected.and_then(|id| items.iter().find(|item| item.id == id).cloned());
        dropdown(items.to_vec(), selected, placeholder, move |opt| on_select(opt.id))
    };
    definition_row(dark, label, control, "Create new", on_add)
}

fn definition_row<'a>(
    dark: bool,
    label: &'static str,
    control: Element<'a, ()>,
    tooltip: &'static str,
    on_add: impl Fn() + 'a,
) -> Element<'a, ()> {
    use crate::core::components::{Icon, field, icon_button};
    use iced::widget::row;

    field(
        label,
        row![control, icon_button(dark, Icon::Add, tooltip, false, on_add)]
            .spacing(sizes::NAV_GAP)
            .align_y(iced::Alignment::Center),
    )
}
