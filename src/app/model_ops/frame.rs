use std::collections::BTreeMap;

use super::super::{App, history::Edit};
use crate::models::{
    frame_property::FrameProperty,
    frame_section::{FrameSection, FrameSectionId},
    material::MaterialId,
};

impl App {
    pub(super) fn place_frame(&self) {
        let before = self.geometry_size();
        self.model.place_frame();
        let after = self.geometry_size();
        let (material, section) = self.properties.frame_defaults();
        if after != before && (material.is_some() || section.is_some()) {
            let frame_index = after.frames - 1;
            self.frame_properties.assign_defaults(frame_index, material, section);
        }
        self.record_added(before);
    }

    pub(super) fn rename_frame(&self, index: usize, label: &str) -> Result<(), &'static str> {
        self.model.rename_frame(index, label)
    }

    pub(super) fn apply_frame_properties(
        &self,
        frames: &[usize],
        material: Option<MaterialId>,
        section: Option<FrameSectionId>,
    ) {
        if let Some(material) = material {
            self.frame_properties.assign_material(frames, Some(material));
        }
        if let Some(section) = section {
            self.frame_properties.assign_section(frames, Some(section));
        }
    }

    pub(super) fn apply_frame_axes(&self, frames: &[usize], axes: Option<(bool, Option<f64>)>) {
        if let Some((invert, roll_deg)) = axes {
            self.model.assign_frame_axes(frames, invert, roll_deg);
        }
    }

    pub(super) fn snapshot_frame_label(
        &self,
        nodes: &[usize],
        frames: &[usize],
        has_label: bool,
    ) -> Option<(usize, String)> {
        if !has_label || frames.len() != 1 || !nodes.is_empty() {
            return None;
        }
        let geometry = self.model.geometry();
        let geo_frames = geometry.frames.lock_ref();
        geo_frames.get(frames[0]).map(|f| (frames[0], f.label.clone()))
    }

    pub(super) fn snapshot_frame_axes(
        &self,
        frames: &[usize],
        include: bool,
    ) -> BTreeMap<usize, ([usize; 2], f64)> {
        if !include {
            return BTreeMap::new();
        }
        let geometry = self.model.geometry();
        let geo_frames = geometry.frames.lock_ref();
        frames
            .iter()
            .filter_map(|&i| geo_frames.get(i).map(|f| (i, (f.nodes, f.roll_deg))))
            .collect()
    }

    pub(super) fn snapshot_frame_properties(
        &self,
        frames: &[usize],
        include: bool,
    ) -> BTreeMap<usize, Option<FrameProperty>> {
        if !include {
            return BTreeMap::new();
        }
        self.frame_properties.snapshot(frames)
    }

    pub(crate) fn commit_frame_sections(&self, items: Vec<FrameSection>) {
        let old_sections = self.frame_sections.items().get_cloned();
        if old_sections.len() == items.len()
            && old_sections
                .iter()
                .zip(&items)
                .all(|(a, b)| a.id == b.id && a.name == b.name && a.geometry.shape() == b.geometry.shape())
        {
            return;
        }
        let old_props = self.frame_properties.items().get_cloned();
        let ids: Vec<_> = items.iter().map(|s| s.id).collect();
        self.frame_sections.replace(items);
        self.frame_properties.retain_sections(&ids);
        self.properties.retain_frame_sections(&ids);
        self.record_edit(Edit::FrameSections {
            frame_sections: old_sections,
            frame_properties: old_props,
        });
    }
}
