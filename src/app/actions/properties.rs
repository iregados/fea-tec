use crate::app::App;
use crate::core::domain::form_validate;
use crate::edit::model_ops;
use crate::edit::model_ops::input::{parse_optional_finite_array, parse_optional_finite_or_zero};
use crate::features::properties_panel::PendingProperty;
use crate::models::assignments::Restraint;
use crate::models::properties::PropertyPatch;

impl App {
    /// Apply the displayed property to the selection in one history entry.
    pub(in crate::app) fn apply_property(&mut self) -> Result<(), &'static str> {
        self.check_edit()?;
        let selected = self.selection.clone();
        let Some(input) = self.properties.pending_property(&selected) else {
            return Ok(());
        };
        let patch = property_patch(input)?;
        if patch.label.is_some()
            && selected.nodes.len() + selected.frames.len() + selected.shells.len() != 1
        {
            return Err("Select one object to edit its label.");
        }
        self.edit(|model, history| {
            model_ops::save_element_properties(
                model, history, &selected.nodes, &selected.frames, &selected.shells, patch,
            )
        })
    }
}

/// Convert only the active form's fields into the model operation's input.
fn property_patch(input: PendingProperty<'_>) -> Result<PropertyPatch, &'static str> {
    let mut patch = PropertyPatch::default();
    let angle_error = "Enter finite numeric angles.";
    match input {
        PendingProperty::Geometry(label, coordinates) => {
            patch.label = label.map(str::to_owned);
            patch.position = parse_optional_finite_array(coordinates, "Enter numeric coordinates.")?;
        }
        PendingProperty::Restraint(dofs) => {
            let [Some(u1), Some(u2), Some(u3), Some(r1), Some(r2), Some(r3)] = dofs else {
                return Err("Set each mixed restraint or choose a preset.");
            };
            patch.restraint = Some(Restraint { u1, u2, u3, r1, r2, r3 });
        }
        PendingProperty::NodeLoad(case, edit) => {
            let load = form_validate::node::parse_patch(edit.coord, &edit.fields)?;
            patch.node_loads.push((case, load));
        }
        PendingProperty::FrameLoad(case, edit) => {
            let load = form_validate::frame::parse_patch(edit.coord, &edit.fields)?;
            patch.frame_loads.push((case, load));
        }
        PendingProperty::ShellLoad(case, edit) => {
            let load = form_validate::shell::parse_patch(edit.coord, &edit.fields)?;
            patch.shell_loads.push((case, load));
        }
        PendingProperty::NodeLocalAxes(angles) => {
            patch.node_axes = parse_optional_finite_array(angles, angle_error)?;
        }
        PendingProperty::FrameLocalAxes(invert, roll) => {
            patch.frame_axes = Some((invert, parse_optional_finite_or_zero(roll, angle_error)?));
        }
        PendingProperty::ShellLocalAxes(angle) => {
            patch.shell_angle = parse_optional_finite_or_zero(Some(angle), angle_error)?;
        }
        PendingProperty::FrameAssignment(label, material, section) => {
            patch.label = label.map(str::to_owned);
            patch.frame_material = material;
            patch.frame_section = section;
        }
        PendingProperty::ShellAssignment { label, material, section } => {
            patch.label = label.map(str::to_owned);
            patch.shell_material = material;
            patch.shell_section = section;
        }
    }
    Ok(patch)
}
