use std::collections::BTreeMap;

use super::super::App;
use crate::models::geometry::{Positions, ShellContext};

impl App {
    pub(super) fn place_node(&self) {
        let before = self.geometry_size();
        self.model.place();
        self.record_added(before);
    }

    pub(super) fn edit_nodes(
        &self,
        nodes: &[usize],
        position: [Option<f64>; 3],
        label: Option<&str>,
    ) -> Result<(), &'static str> {
        let shell_props_ref = self.shell_properties.items();
        let shell_props = shell_props_ref.lock_ref();
        let materials_ref = self.materials.items();
        let materials = materials_ref.lock_ref();
        let shell_sections = self.shell_sections.lock_ref();
        let shells_ctx = ShellContext {
            properties: &shell_props,
            materials: &materials,
            sections: &shell_sections,
        };
        self.model.edit_nodes(nodes, position, label, &shells_ctx)
    }

    pub(super) fn apply_node_axes(&self, nodes: &[usize], axes: [Option<f64>; 3]) {
        if axes.iter().any(Option::is_some) {
            self.model.assign_node_axes(nodes, axes);
        }
    }

    pub(super) fn snapshot_node_positions(
        &self,
        nodes: &[usize],
        position: [Option<f64>; 3],
    ) -> Positions {
        if !position.iter().any(Option::is_some) {
            return BTreeMap::new();
        }
        let geometry = self.model.geometry();
        let geo_nodes = geometry.nodes.lock_ref();
        nodes
            .iter()
            .filter_map(|&i| geo_nodes.get(i).map(|n| (i, n.position)))
            .collect()
    }

    pub(super) fn snapshot_node_label(
        &self,
        nodes: &[usize],
        frames: &[usize],
        has_label: bool,
    ) -> Option<(usize, String)> {
        if !has_label || nodes.len() != 1 || !frames.is_empty() {
            return None;
        }
        let geometry = self.model.geometry();
        let geo_nodes = geometry.nodes.lock_ref();
        geo_nodes.get(nodes[0]).map(|n| (nodes[0], n.label.clone()))
    }

    pub(super) fn snapshot_node_axes(
        &self,
        nodes: &[usize],
        axes: [Option<f64>; 3],
    ) -> BTreeMap<usize, [f64; 3]> {
        if !axes.iter().any(Option::is_some) {
            return BTreeMap::new();
        }
        let geometry = self.model.geometry();
        let geo_nodes = geometry.nodes.lock_ref();
        nodes
            .iter()
            .filter_map(|&i| geo_nodes.get(i).map(|n| (i, n.local_angles_deg)))
            .collect()
    }
}
