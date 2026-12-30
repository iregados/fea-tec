//! Shell element property assignments (material and section).
use std::collections::BTreeMap;

use futures_signals::signal::{Mutable, ReadOnlyMutable};

use super::material::MaterialId;
use super::shell_section::ShellSectionId;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct ShellProperty {
    pub(crate) material: Option<MaterialId>,
    pub(crate) section: Option<ShellSectionId>,
}

impl ShellProperty {
    pub(crate) fn is_empty(&self) -> bool {
        self.material.is_none() && self.section.is_none()
    }
}

#[derive(Default)]
pub(crate) struct ShellProperties(Mutable<BTreeMap<usize, ShellProperty>>);

impl ShellProperties {
    pub(crate) fn copy_shells(&self, copies: &super::geometry::Copies) {
        super::geometry::Copies::assignments(&mut self.0.lock_mut(), &copies.shells);
    }

    pub(crate) fn remove_shells(&self, removed: &[usize]) -> BTreeMap<usize, ShellProperty> {
        super::geometry::reindex(&mut self.0.lock_mut(), removed)
    }

    pub(crate) fn restore_shells(
        &self,
        indices: &super::geometry::RestoredIndices,
        deleted: &mut BTreeMap<usize, ShellProperty>,
        materials: &[super::material::Material],
        sections: &super::shell_section::ShellSectionLibrary,
    ) {
        deleted.retain(|_, property| {
            if property.material.is_some_and(|id| !materials.iter().any(|m| m.id == id)) {
                property.material = None;
            }
            if property.section.is_some_and(|id| !sections.iter().any(|s| s.id == id)) {
                property.section = None;
            }
            !property.is_empty()
        });
        indices.restore(&mut self.0.lock_mut(), deleted);
    }

    pub(crate) fn items(&self) -> ReadOnlyMutable<BTreeMap<usize, ShellProperty>> {
        self.0.read_only()
    }

    pub(crate) fn replace(&self, items: BTreeMap<usize, ShellProperty>) {
        self.0.set(items);
    }

    pub(crate) fn assign_material(&self, shells: &[usize], material: Option<MaterialId>) {
        let mut state = self.0.lock_mut();
        for &shell in shells {
            let entry = state.entry(shell).or_default();
            entry.material = material;
            if entry.is_empty() {
                state.remove(&shell);
            }
        }
    }

    pub(crate) fn assign_section(&self, shells: &[usize], section: Option<ShellSectionId>) {
        let mut state = self.0.lock_mut();
        for &shell in shells {
            let entry = state.entry(shell).or_default();
            entry.section = section;
            if entry.is_empty() {
                state.remove(&shell);
            }
        }
    }

    pub(crate) fn retain_materials(&self, ids: &[MaterialId]) {
        let mut state = self.0.lock_mut();
        state.retain(|_, prop| {
            if prop.material.is_some_and(|id| !ids.contains(&id)) {
                prop.material = None;
            }
            !prop.is_empty()
        });
    }

    pub(crate) fn retain_sections(&self, ids: &[ShellSectionId]) {
        let mut state = self.0.lock_mut();
        state.retain(|_, prop| {
            if prop.section.is_some_and(|id| !ids.contains(&id)) {
                prop.section = None;
            }
            !prop.is_empty()
        });
    }

    pub(crate) fn snapshot(&self, shells: &[usize]) -> BTreeMap<usize, Option<ShellProperty>> {
        let state = self.0.lock_ref();
        shells.iter().map(|&i| (i, state.get(&i).cloned())).collect()
    }

    pub(crate) fn restore_entries(&self, entries: &BTreeMap<usize, Option<ShellProperty>>) {
        let mut state = self.0.lock_mut();
        for (&shell, value) in entries {
            match value {
                Some(prop) if !prop.is_empty() => {
                    state.insert(shell, prop.clone());
                }
                _ => {
                    state.remove(&shell);
                }
            }
        }
    }

    pub(crate) fn assign_defaults(&self, shell: usize, material: Option<MaterialId>, section: Option<ShellSectionId>) {
        let prop = ShellProperty { material, section };
        if !prop.is_empty() {
            self.0.lock_mut().insert(shell, prop);
        }
    }
}
