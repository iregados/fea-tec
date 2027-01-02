mod frame_assignment;
mod frame_load;
mod shell_load;
mod frame_local_axes;
mod geometry;
mod load;
mod node_load;
mod node_local_axes;
mod restraint;
mod section_selector;
mod shell_assignment;
mod shell_local_axes;

use iced::widget::{column, row, text};
use iced::{Alignment, Element, Fill};

use super::super::super::domain::PropertySection;
use super::{Message, ViewModel};
use crate::core::components::text_button;
use crate::core::theme::{colors, sizes, typography};
use super::ModelState;

pub(super) fn view<'a>(
    dark: bool,
    model: &'a ViewModel,
    data: &ModelState,
) -> Element<'a, Message> {
    let geometry = &data.geometry;
    let nodes = &data.selection.nodes;
    let frames = &data.selection.frames;
    let shells = &data.selection.shells;
    if nodes.is_empty() && frames.is_empty() && shells.is_empty() {
        return super::form(
            text("Select nodes, frames or shells to edit properties.")
                .size(typography::SMALL)
                .style(colors::muted)
                .into(),
        );
    }

    let draft = model.properties_draft();
    let edits = &draft.edits;

    let geo_nodes = &geometry.nodes;
    let geo_frames = &geometry.frames;
    let available = PropertySection::available(!nodes.is_empty(), !frames.is_empty(), !shells.is_empty());
    let active = model.active_section(&available);
    let mut apply = text_button("Apply");
    if model.pending(active).is_some() {
        apply = apply.on_press(Message::ApplyProperty);
    }
    let (count, entity) = match active {
        PropertySection::Geometry
        | PropertySection::Restraint
        | PropertySection::NodeLoad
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
            geometry::view(model, nodes, frames.is_empty() && shells.is_empty(), geo_nodes, edits)
        }
        PropertySection::Restraint => {
            restraint::view(model, nodes, &data.assignments.restraints, edits.dofs)
        }
        PropertySection::NodeLoad => {
            node_load::view(dark, model, data, edits.node.as_ref())
        }
        PropertySection::NodeLocalAxes => {
            node_local_axes::view(model, nodes, geo_nodes, &edits.node_axes)
        }
        PropertySection::FrameAssignment => {
            frame_assignment::view(dark, model, geo_frames, data, edits)
        }
        PropertySection::ShellAssignment => {
            shell_assignment::view(dark, model, geometry, data, draft)
        }
        PropertySection::FrameLoad => {
            frame_load::view(dark, model, data, edits.frame.as_ref())
        }
        PropertySection::ShellLoad => {
            shell_load::view(dark, model, data, edits.shell.as_ref())
        }
        PropertySection::ShellLocalAxes => shell_local_axes::view(
            model, shells, &geometry.shells, edits.shell_angle.as_ref(),
        ),
        PropertySection::FrameLocalAxes => frame_local_axes::view(
            model,
            frames,
            geo_frames,
            edits.frame_invert,
            edits.frame_roll.as_ref(),
        ),
    };

    column![selector, super::form(section.push(body).into())].into()
}
