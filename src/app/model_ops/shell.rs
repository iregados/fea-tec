use std::collections::BTreeMap;

use super::super::{App, history::{Edit, PropertySnapshot}};
use super::PropertyPatch;
use crate::models::geometry::{Shell, ShellNodes};
use crate::models::material::MaterialId;
use crate::models::shell_property::ShellProperty;
use crate::models::shell_section::{ShellSectionId, ShellSectionLibrary};

impl App {
    pub(super) fn prepare_shell_properties(
        &self,
        selected: &[usize],
        patch: &PropertyPatch,
        label: Option<String>,
        before: &mut PropertySnapshot,
    ) -> Result<BTreeMap<usize, Shell>, &'static str> {
        let mut changes = BTreeMap::new();
        if label.is_none() && patch.shell_material.is_none() && patch.shell_section.is_none()
            && patch.shell_angle.is_none()
        {
            return Ok(changes);
        }
        // Validate against the coordinates from this same Apply before writing either edit.
        let mut positions = before.positions.clone();
        for point in positions.values_mut() {
            for (coordinate, edit) in point.iter_mut().zip(patch.position) {
                if let Some(value) = edit {
                    *coordinate = value;
                }
            }
        }
        let geometry = self.model.geometry();
        let shells = geometry.shells.lock_ref();
        let nodes = geometry.nodes.lock_ref();
        let materials = self.materials.items();
        let materials = materials.lock_ref();
        let shell_sections = self.shell_sections.lock_ref();
        let shell_props = self.shell_properties.items();
        let shell_props = shell_props.lock_ref();
        for &i in selected {
            let shell = shells.get(i).ok_or("Select an existing shell.")?;
            let mut next = shell.clone();
            if let Some(value) = &label {
                next.label.clone_from(value);
            }
            next.set_axes(patch.shell_angle, &nodes, &positions)?;
            let mut proposed_prop = shell_props.get(&i).cloned().unwrap_or_default();
            if let Some(material) = patch.shell_material {
                proposed_prop.material = material;
            }
            if let Some(section) = patch.shell_section {
                proposed_prop.section = section;
            }
            let prop_ref = (!proposed_prop.is_empty()).then_some(&proposed_prop);
            next.validate(prop_ref, &nodes, &materials, &shell_sections, &positions)?;
            if next != *shell {
                before.shells.insert(i, shell.clone());
                changes.insert(i, next);
            }
        }
        Ok(changes)
    }

    pub(super) fn apply_shell_properties(
        &self,
        shells: &[usize],
        material: Option<Option<MaterialId>>,
        section: Option<Option<ShellSectionId>>,
    ) {
        if let Some(material) = material {
            self.shell_properties.assign_material(shells, material);
        }
        if let Some(section) = section {
            self.shell_properties.assign_section(shells, section);
        }
    }

    pub(super) fn snapshot_shell_properties(
        &self,
        shells: &[usize],
        include: bool,
    ) -> BTreeMap<usize, Option<ShellProperty>> {
        if !include {
            return BTreeMap::new();
        }
        self.shell_properties.snapshot(shells)
    }

    pub(crate) fn commit_shell_sections(&self, sections: ShellSectionLibrary) -> Result<(), &'static str> {
        let old_sections = self.shell_sections.get_cloned();
        if old_sections == sections {
            return Ok(());
        }
        let ids: Vec<_> = sections.iter().map(|s| s.id).collect();
        let geometry = self.model.geometry();
        let nodes = geometry.nodes.lock_ref();
        let shells = geometry.shells.lock_ref();
        let materials = self.materials.items();
        let materials = materials.lock_ref();
        let shell_props = self.shell_properties.items();
        let shell_props = shell_props.lock_ref();
        for (i, shell) in shells.iter().enumerate() {
            if let Some(prop) = shell_props.get(&i)
                && let Some(id) = prop.section
            {
                let old_t = old_sections.iter().find(|s| s.id == id).map(|s| s.thickness_m());
                let new_t = sections.iter().find(|s| s.id == id).map(|s| s.thickness_m());
                if old_t != new_t {
                    let mut next = prop.clone();
                    if new_t.is_none() {
                        next.section = None;
                    }
                    let prop_ref = (!next.is_empty()).then_some(&next);
                    shell.validate(prop_ref, &nodes, &materials, &sections, &Default::default())?;
                }
            }
        }
        drop(shell_props);
        let old_props = self.shell_properties.items().get_cloned();
        self.shell_sections.set(sections);
        self.shell_properties.retain_sections(&ids);
        self.properties.retain_shell_sections(&self.shell_sections.lock_ref());
        self.record_edit(Edit::ShellSections {
            shell_sections: old_sections,
            shell_properties: old_props,
        });
        Ok(())
    }

    /// Commit the completed perimeter. Draft picks stay outside history.
    pub(in crate::app) fn pick_shell(&self) {
        self.model.pick_shell(|corners| {
            let (material, section) = self.properties.shell_defaults();
            self.place_shell(corners, material, section)
        });
    }

    fn place_shell(
        &self,
        corners: ShellNodes,
        material: Option<MaterialId>,
        section: Option<ShellSectionId>,
    ) -> Result<(), &'static str> {
        if self.locker.locked() || self.locker.busy() {
            return Err("Unlock the model before editing.");
        }
        let before = self.geometry_size();
        let prop = ShellProperty { material, section };
        let prop_ref = (!prop.is_empty()).then_some(&prop);
        self.model.place_shell(
            corners,
            prop_ref,
            &self.materials.items().lock_ref(),
            &self.shell_sections.lock_ref(),
        )?;
        let after = self.geometry_size();
        if after != before && (material.is_some() || section.is_some()) {
            self.shell_properties.assign_defaults(after.shells - 1, material, section);
        }
        self.record_added(before);
        Ok(())
    }
}
