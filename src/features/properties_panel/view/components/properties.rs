mod frame_assignment;
mod frame_load;
mod shell_load;
mod frame_local_axes;
mod geometry;
mod load;
mod nodal_load;
mod node_local_axes;
mod restraint;
mod section_selector;
mod shell_assignment;
mod shell_local_axes;

use std::collections::BTreeMap;
use std::sync::Arc;

use iced::widget::{column, row, text};
use iced::{Alignment, Element, Fill};

use super::super::super::domain::PropertySection;
use super::super::view_model::NamedOption;
use super::{DefinitionAction, PropertyPatch, ViewModel};
use crate::core::components::text_button;
use crate::core::theme::{colors, sizes, typography};
use crate::models::frame_property::FrameProperty;
use crate::models::geometry::Geometry;
use crate::models::load::LoadState;
use crate::models::material::MaterialId;
use crate::models::restraint::RestraintMap;
use crate::models::frame_section::FrameSectionId;
use crate::models::shell_property::ShellProperty;

pub(super) struct PropertiesSnapshot {
    pub(crate) selected_nodes: Arc<Vec<usize>>,
    pub(crate) selected_frames: Arc<Vec<usize>>,
    pub(crate) selected_shells: Arc<Vec<usize>>,
    pub(crate) shell_sections: futures_signals::signal::ReadOnlyMutable<crate::models::shell_section::ShellSectionLibrary>,
    pub(crate) restraints: Arc<RestraintMap>,
    pub(crate) frame_properties: BTreeMap<usize, FrameProperty>,
    pub(crate) shell_properties: BTreeMap<usize, ShellProperty>,
    pub(crate) loads: LoadState,
    pub(crate) materials: Vec<NamedOption<MaterialId>>,
    pub(crate) frame_sections: Vec<NamedOption<FrameSectionId>>,
}

pub(super) fn view<'a>(
    dark: bool,
    model: &'a ViewModel,
    geometry: &Geometry,
    data: &PropertiesSnapshot,
    on_property: impl Fn(PropertyPatch) -> Result<(), &'static str> + 'a,
    on_define: impl Fn(DefinitionAction) + Copy + 'a,
) -> Element<'a, ()> {
    let nodes = &data.selected_nodes;
    let frames = &data.selected_frames;
    let shells = &data.selected_shells;
    if nodes.is_empty() && frames.is_empty() && shells.is_empty() {
        return super::form(
            text("Select nodes, frames or shells to edit properties.")
                .size(typography::SMALL)
                .style(colors::muted)
                .into(),
        );
    }

    let active_case = model.active_case(&data.loads);
    let draft = model.properties_draft();
    let edits = &draft.edits;

    let mut apply = text_button("Apply");
    if edits.pending() {
        let loads = data.loads.clone();
        apply = apply.on_press_with(move || model.save(&loads, &on_property));
    }

    let geo_nodes = geometry.nodes.lock_ref();
    let geo_frames = geometry.frames.lock_ref();
    let available = PropertySection::available(!nodes.is_empty(), !frames.is_empty(), !shells.is_empty());
    let active = model.active_section(&available);
    let (count, entity) = match active {
        PropertySection::Geometry
        | PropertySection::Restraint
        | PropertySection::NodalLoad
        | PropertySection::NodeLocalAxes => (nodes.len(), "node"),
        PropertySection::FrameAssignment
        | PropertySection::FrameLoad
        | PropertySection::FrameLocalAxes => (frames.len(), "frame"),
        PropertySection::ShellAssignment
        | PropertySection::ShellLoad
        | PropertySection::ShellLocalAxes => (shells.len(), "shell"),
    };
    let title = format!("{count} {entity}{}", if count == 1 { "" } else { "s" });
    let header = row![
        text(title).size(typography::SUBTITLE).width(Fill),
        apply,
    ]
    .align_y(Alignment::Center)
    .spacing(sizes::FIELD_GAP);

    let mut section = column![header].spacing(sizes::FIELD_GAP);
    if let Some(error) = &edits.error {
        section = section.push(text(error.clone()).size(typography::SMALL).style(colors::error));
    }

    let selector = section_selector::view(available, active, model);

    let body = match active {
        PropertySection::Geometry => {
            geometry::view(model, nodes, frames.is_empty() && shells.is_empty(), &geo_nodes, edits)
        }
        PropertySection::Restraint => {
            restraint::view(model, nodes, &data.restraints, edits.dofs)
        }
        PropertySection::NodalLoad => {
            nodal_load::view(dark, model, data, active_case, &edits.nodal, on_define)
        }
        PropertySection::NodeLocalAxes => {
            node_local_axes::view(model, nodes, &geo_nodes, &edits.node_axes)
        }
        PropertySection::FrameAssignment => {
            frame_assignment::view(dark, model, &geo_frames, data, edits, on_define)
        }
        PropertySection::ShellAssignment => {
            shell_assignment::view(dark, model, geometry, data, &draft, on_define)
        }
        PropertySection::FrameLoad => {
            frame_load::view(dark, model, data, active_case, &edits.frame, on_define)
        }
        PropertySection::ShellLoad => {
            shell_load::view(dark, model, data, active_case, &edits.shell, on_define)
        }
        PropertySection::ShellLocalAxes => shell_local_axes::view(
            model, shells, &geometry.shells.lock_ref(), edits.shell_angle.as_ref(),
        ),
        PropertySection::FrameLocalAxes => frame_local_axes::view(
            model,
            frames,
            &geo_frames,
            edits.frame_invert,
            edits.frame_roll.as_ref(),
        ),
    };

    column![selector, super::form(section.push(body).into())].into()
}
