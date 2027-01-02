use std::fmt::Write;

use super::Viewport;
use crate::app::state::{FrameLoad, LoadKind, NodeLoad, ShellLoad};
use crate::core::domain::geometry::{corner_average, frame_midpoint};
use crate::core::domain::viewport::{is_load_axis_selected, selected_shell_load_component};

impl Viewport {
    /// Estimates the byte size of label glyph instances for the active visibility flags.
    pub(super) fn label_bytes_hint(&self) -> usize {
        let v = self.state.viewport.visibility;
        let mut glyphs = 0usize;
        if v.nodes && v.node_labels {
            glyphs += self.state.geometry.nodes.len() * 6;
        }
        if v.frames && (v.frame_labels || v.frame_materials || v.frame_sections) {
            let per_frame = usize::from(v.frame_labels) * 8
                + usize::from(v.frame_sections) * 8
                + usize::from(v.frame_materials) * 8;
            glyphs += self.state.geometry.frames.len() * per_frame;
        }
        if v.shells && (v.shell_labels || v.shell_materials || v.shell_sections) {
            let per_shell = usize::from(v.shell_labels) * 8
                + usize::from(v.shell_sections) * 8
                + usize::from(v.shell_materials) * 8;
            glyphs += self.state.geometry.shells.len() * per_shell;
        }
        glyphs * 32
    }

    /// Iterates over all visible entity labels and load value annotations.
    pub(super) fn for_each_label(&self, mut label: impl FnMut([f64; 3], &str, u32)) {
        let v = self.state.viewport.visibility;
        let nodes = &self.state.geometry.nodes;
        let frames = &self.state.geometry.frames;
        let mut value = String::new();
        if v.nodes && v.node_labels {
            for (_, node) in nodes.iter() {
                label(node.position, &node.label, 0);
            }
        }
        let need_materials = (v.frames && v.frame_materials) || (v.shells && v.shell_materials);
        let materials = need_materials.then_some(&self.state.definitions.materials);
        if v.frames && (v.frame_labels || v.frame_materials || v.frame_sections) {
            let properties = (v.frame_sections || v.frame_materials).then_some(&self.state.assignments.frame_assignments);
            let sections = v.frame_sections.then_some(&self.state.definitions.frame_sections);
            for (id, frame) in frames.iter() {
                value.clear();
                let mut append = |part: &str| {
                    if !value.is_empty() {
                        value.push_str(" · ");
                    }
                    value.push_str(part);
                };
                if v.frame_labels {
                    append(frame.label.as_str());
                }
                if let Some(props) = properties.as_ref()
                    && let Some(property) = props.get(id)
                {
                    if v.frame_sections
                        && let Some(sec_id) = property.section
                        && let Some(sec) = sections.as_ref().and_then(|s| s.get(sec_id))
                    {
                        append(sec.name.as_str());
                    }
                    if v.frame_materials
                        && let Some(mat_id) = property.material
                        && let Some(mat) = materials.as_ref().and_then(|m| m.get(mat_id))
                    {
                        append(mat.name.as_str());
                    }
                }
                if !value.is_empty()
                    && let Some(pos) = frame_midpoint(frame, nodes)
                {
                    label(pos, &value, 0);
                }
            }
        }
        if v.shells && (v.shell_labels || v.shell_materials || v.shell_sections) {
            let shells = &self.state.geometry.shells;
            let properties =
                (v.shell_sections || v.shell_materials).then_some(&self.state.assignments.shell_assignments);
            let sections = v.shell_sections.then_some(&self.state.definitions.shell_sections);
            for (id, shell) in shells.iter() {
                value.clear();
                let mut append = |part: &str| {
                    if !value.is_empty() {
                        value.push_str(" · ");
                    }
                    value.push_str(part);
                };
                if v.shell_labels {
                    append(shell.label.as_str());
                }
                if let Some(props) = properties.as_ref()
                    && let Some(property) = props.get(id)
                {
                    if v.shell_sections
                        && let Some(sec_id) = property.section
                        && let Some(sec) = sections.as_ref().and_then(|s| s.get(sec_id))
                    {
                        append(sec.name.as_str());
                    }
                    if v.shell_materials
                        && let Some(mat_id) = property.material
                        && let Some(mat) = materials.as_ref().and_then(|m| m.get(mat_id))
                    {
                        append(mat.name.as_str());
                    }
                }
                if !value.is_empty() {
                    label(corner_average(shell, nodes), &value, 0);
                }
            }
        }
        if v.loads && v.values && v.load_axis.is_some() {
            let loads = &self.state.assignments.loads;
            let selected = self.state.viewport.displayed_case;
            if let Some(case) = selected.and_then(|id| loads.get(id)) {
                match v.load_kind {
                    LoadKind::Node => {
                        for (id, load) in case.node_loads.iter() {
                            if (0..6).any(|i| {
                                is_load_axis_selected(v.load_axis, load.coord, i % 3) && load.get(i) != 0.0
                            }) {
                                value.clear();
                                value.push_str(&case.name);
                                for (i, axis) in NodeLoad::labels(load.coord).iter().enumerate() {
                                    let unit = if i < 3 { "kN" } else { "kN·m" };
                                    if is_load_axis_selected(v.load_axis, load.coord, i % 3) {
                                        append_load_component(&mut value, axis, load.get(i), unit);
                                    }
                                }
                                if let Some(node) = nodes.get(id) {
                                    label(node.position, &value, 1);
                                }
                            }
                        }
                    }
                    LoadKind::Frame => {
                        for (id, load) in case.frame_loads.iter() {
                            if (0..3).any(|i| {
                                is_load_axis_selected(v.load_axis, load.coord, i) && load.get(i) != 0.0
                            }) {
                                value.clear();
                                let _ = write!(value, "{} ({})", case.name, load.coord);
                                for (i, axis) in FrameLoad::labels(load.coord).iter().enumerate() {
                                    if is_load_axis_selected(v.load_axis, load.coord, i) {
                                        append_load_component(&mut value, axis, load.get(i), "kN/m");
                                    }
                                }
                                if let Some(pos) = frames.get(id).and_then(|f| frame_midpoint(f, nodes)) {
                                    label(pos, &value, 1);
                                }
                            }
                        }
                    }
                    LoadKind::Shell => {
                        let shells = &self.state.geometry.shells;
                        for (id, load) in case.shell_loads.iter() {
                            if let Some((i, pressure)) = selected_shell_load_component(load, v.load_axis) {
                                value.clear();
                                let _ = write!(value, "{} ({})", case.name, load.coord);
                                append_load_component(&mut value, ShellLoad::labels(load.coord)[i], pressure, "kN/m²");
                                if let Some(shell) = shells.get(id) {
                                    label(corner_average(shell, nodes), &value, 1);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Appends a non-zero load component and unit to `text`.
fn append_load_component(text: &mut String, axis: &str, value: f64, unit: &str) {
    if value != 0.0 {
        let _ = write!(text, "  {axis} {value} {unit}");
    }
}
