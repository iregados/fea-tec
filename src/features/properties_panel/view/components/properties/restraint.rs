use iced::widget::{column, container, row};
use iced::{Element, Fill};

use super::super::super::super::domain::common_restraint_dofs;
use super::super::super::ViewModel;
use crate::core::components::{field, muted_button, tri_toggle};
use crate::core::theme::sizes;
use crate::models::restraint::{Restraint, RestraintMap};

pub(super) fn view<'a>(
    model: &'a ViewModel,
    nodes: &[usize],
    restraints: &RestraintMap,
    edits_dofs: [Option<bool>; 6],
) -> Element<'a, ()> {
    let mut dofs = common_restraint_dofs(nodes, restraints);
    for (slot, edit) in dofs.iter_mut().zip(edits_dofs) {
        if edit.is_some() {
            *slot = edit;
        }
    }
    let presets = row![
        muted_button("Fixed")
            .padding(sizes::NAV_GAP)
            .width(Fill)
            .on_press_with(move || model.set_restraint_preset(Restraint::FIXED)),
        muted_button("Pin")
            .padding(sizes::NAV_GAP)
            .width(Fill)
            .on_press_with(move || model.set_restraint_preset(Restraint::PINNED)),
        muted_button("Free")
            .padding(sizes::NAV_GAP)
            .width(Fill)
            .on_press_with(move || model.set_restraint_preset(Restraint::FREE)),
    ]
    .spacing(sizes::NAV_GAP);

    let dof_toggle = |label: &'a str, index: usize| {
        container(tri_toggle(label, dofs[index], move |v| {
            model.toggle_restraint_dof(index, v);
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
