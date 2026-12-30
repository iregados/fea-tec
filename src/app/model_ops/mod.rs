mod frame;
mod load;
mod material;
mod node;
mod restraint;
mod shell;
mod transform;

use super::App;
use super::history::{Edit, PropertySnapshot};
use crate::features::properties_panel::{Creation, PropertyPatch};

impl App {
    pub(crate) fn place_geometry(&self, kind: Creation) {
        match kind {
            Creation::Node => self.place_node(),
            Creation::Frame => self.place_frame(),
            Creation::Shell => self.pick_shell(),
        }
    }

    fn snapshot_properties(
        &self,
        nodes: &[usize],
        frames: &[usize],
        shells: &[usize],
        patch: &PropertyPatch,
    ) -> PropertySnapshot {
        PropertySnapshot {
            shells: Default::default(),
            positions: self.snapshot_node_positions(nodes, patch.position),
            node_label: self.snapshot_node_label(nodes, frames, patch.label.is_some()),
            frame_label: self.snapshot_frame_label(nodes, frames, patch.label.is_some()),
            node_axes: self.snapshot_node_axes(nodes, patch.node_axes),
            frame_axes: self.snapshot_frame_axes(frames, patch.frame_axes.is_some()),
            restraints: self.snapshot_restraints(nodes, patch.restraint.is_some()),
            frame_properties: self.snapshot_frame_properties(
                frames,
                patch.frame_material.is_some() || patch.frame_section.is_some(),
            ),
            shell_properties: self.snapshot_shell_properties(
                shells,
                patch.shell_material.is_some() || patch.shell_section.is_some(),
            ),
            nodal_loads: self.snapshot_nodal_loads(nodes, &patch.nodal_loads),
            frame_loads: self.snapshot_frame_loads(frames, &patch.frame_loads),
            shell_loads: self.snapshot_shell_loads(shells, &patch.shell_loads),
        }
    }

    pub(crate) fn apply_property_patch(
        &self,
        nodes: &[usize],
        frames: &[usize],
        shells: &[usize],
        patch: PropertyPatch,
    ) -> Result<(), &'static str> {
        if self.locker.locked() {
            return Err("Unlock the model before editing.");
        }
        let expected = self.geometry_size();
        if !patch.shell_loads.is_empty() {
            let state = self.loads.state();
            let loads = state.lock_ref();
            if shells.is_empty() || shells.iter().any(|&i| i >= expected.shells) {
                return Err("Select existing shells to assign loads.");
            }
            if patch.shell_loads.iter().any(|(id, _)| loads.case(*id).is_none()) {
                return Err("The shell load case no longer exists.");
            }
        }
        let mut before = self.snapshot_properties(nodes, frames, shells, &patch);
        let shell_label = match (nodes, frames, shells, patch.label.as_deref()) {
            ([], [], [i], Some(value)) => Some(self.model.shell_label(*i, value)?),
            (_, _, [_, ..], Some(_)) => return Err("Select one object to edit its label."),
            _ => None,
        };
        let changed_shells = self.prepare_shell_properties(shells, &patch, shell_label, &mut before)?;

        if patch.position.iter().any(Option::is_some) || (patch.label.is_some() && shells.is_empty()) {
            match (nodes, frames, patch.label.as_deref()) {
                ([_], [], _) | ([_, ..], _, None) => {
                    self.edit_nodes(nodes, patch.position, patch.label.as_deref())?;
                }
                ([], [i], Some(value)) => {
                    self.rename_frame(*i, value)?;
                }
                _ => return Err("Select one node or frame to edit its label."),
            }
        }
        self.model.apply_shell_properties(&changed_shells);
        self.apply_shell_properties(shells, patch.shell_material, patch.shell_section);
        self.apply_restraint_edit(nodes, patch.restraint);
        self.apply_node_axes(nodes, patch.node_axes);
        self.apply_frame_properties(frames, patch.frame_material, patch.frame_section);
        self.apply_frame_axes(frames, patch.frame_axes);
        self.apply_nodal_loads(nodes, &patch.nodal_loads);
        self.apply_frame_loads(frames, &patch.frame_loads);
        self.apply_shell_loads(shells, &patch.shell_loads);

        let mut after = self.snapshot_properties(nodes, frames, shells, &patch);
        after.shells = changed_shells;
        if before != after {
            self.record_edit(Edit::Properties {
                expected,
                before: Box::new(before),
                after: Box::new(after),
            });
        }
        Ok(())
    }
}
