//! Frame element property assignments (material and section).
use std::collections::BTreeMap;

use futures_signals::signal::{Mutable, ReadOnlyMutable};

use super::material::MaterialId;
use super::frame_section::FrameSectionId;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct FrameProperty {
    pub(crate) material: Option<MaterialId>,
    pub(crate) section: Option<FrameSectionId>,
}

impl FrameProperty {
    fn is_empty(&self) -> bool {
        self.material.is_none() && self.section.is_none()
    }
}

#[derive(Default)]
pub(crate) struct FrameProperties(Mutable<BTreeMap<usize, FrameProperty>>);

impl FrameProperties {
    pub(crate) fn copy_frames(&self, copies: &super::geometry::Copies) {
        super::geometry::Copies::assignments(&mut self.0.lock_mut(), &copies.frames);
    }

    pub(crate) fn remove_frames(&self, removed: &[usize]) -> BTreeMap<usize, FrameProperty> {
        super::geometry::reindex(&mut self.0.lock_mut(), removed)
    }

    pub(crate) fn restore_frames(
        &self,
        indices: &super::geometry::RestoredIndices,
        deleted: &mut BTreeMap<usize, FrameProperty>,
        materials: &[super::material::Material],
        sections: &[super::frame_section::FrameSection],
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

    pub(crate) fn items(&self) -> ReadOnlyMutable<BTreeMap<usize, FrameProperty>> {
        self.0.read_only()
    }

    pub(crate) fn replace(&self, items: BTreeMap<usize, FrameProperty>) {
        self.0.set(items);
    }

    pub(crate) fn assign_material(&self, frames: &[usize], material: Option<MaterialId>) {
        let mut state = self.0.lock_mut();
        for &frame in frames {
            let entry = state.entry(frame).or_default();
            entry.material = material;
            if entry.is_empty() {
                state.remove(&frame);
            }
        }
    }

    pub(crate) fn assign_section(&self, frames: &[usize], section: Option<FrameSectionId>) {
        let mut state = self.0.lock_mut();
        for &frame in frames {
            let entry = state.entry(frame).or_default();
            entry.section = section;
            if entry.is_empty() {
                state.remove(&frame);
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

    pub(crate) fn retain_sections(&self, ids: &[FrameSectionId]) {
        let mut state = self.0.lock_mut();
        state.retain(|_, prop| {
            if prop.section.is_some_and(|id| !ids.contains(&id)) {
                prop.section = None;
            }
            !prop.is_empty()
        });
    }

    pub(crate) fn snapshot(&self, frames: &[usize]) -> BTreeMap<usize, Option<FrameProperty>> {
        let state = self.0.lock_ref();
        frames.iter().map(|&i| (i, state.get(&i).cloned())).collect()
    }

    pub(crate) fn restore_entries(&self, entries: &BTreeMap<usize, Option<FrameProperty>>) {
        let mut state = self.0.lock_mut();
        for (&frame, value) in entries {
            match value {
                Some(prop) if !prop.is_empty() => {
                    state.insert(frame, prop.clone());
                }
                _ => {
                    state.remove(&frame);
                }
            }
        }
    }

    pub(crate) fn assign_defaults(&self, frame: usize, material: Option<MaterialId>, section: Option<FrameSectionId>) {
        let prop = FrameProperty { material, section };
        if !prop.is_empty() {
            self.0.lock_mut().insert(frame, prop);
        }
    }
}
