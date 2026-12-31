use iced::widget::{column, container, row};
use iced::{Element, Fill};

use super::super::super::super::domain::node;
use super::super::super::{Message, ViewModel};
use crate::core::components::{field, muted_button, tri_toggle};
use crate::core::theme::sizes;
use crate::models::geometry::NodeId;
use crate::models::assignments::Restraint;
use crate::models::utils::EntityStore;

pub(super) fn view<'a>(
    _model: &'a ViewModel,
    nodes: &[NodeId],
    restraints: &EntityStore<NodeId, Restraint>,
    draft: Option<[Option<bool>; 6]>,
) -> Element<'a, Message> {
    let dofs = draft.unwrap_or_else(|| node::restraint_dofs(nodes, restraints));
    let presets = row![
        muted_button("Fixed")
            .padding(sizes::NAV_GAP)
            .width(Fill)
            .on_press(Message::SetRestraintPreset(Restraint::FIXED)),
        muted_button("Pin")
            .padding(sizes::NAV_GAP)
            .width(Fill)
            .on_press(Message::SetRestraintPreset(Restraint::PINNED)),
        muted_button("Free")
            .padding(sizes::NAV_GAP)
            .width(Fill)
            .on_press(Message::SetRestraintPreset(Restraint::FREE)),
    ]
    .spacing(sizes::NAV_GAP);

    let dof_toggle = |label: &'a str, index: usize| {
        container(tri_toggle(label, dofs[index], move |v| {
            let mut updated = dofs;
            updated[index] = Some(v);
            Message::EditRestraint(updated)
        }))
        .width(Fill)
    };

    let dof_rows = column![
        row![dof_toggle("U1", 0), dof_toggle("R1", 3)].spacing(sizes::CONTROL_GAP),
        row![dof_toggle("U2", 1), dof_toggle("R2", 4)].spacing(sizes::CONTROL_GAP),
        row![dof_toggle("U3", 2), dof_toggle("R3", 5)].spacing(sizes::CONTROL_GAP),
    ]
    .spacing(sizes::FIELD_GAP);

    column![
        field("Preset", presets),
        field("Restrained DOFs", dof_rows),
    ]
    .spacing(sizes::FIELD_GAP)
    .into()
}
