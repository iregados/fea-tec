use std::collections::HashMap;
use std::fmt::Write;

use super::Viewport;
use crate::models::{
    frame_section::FrameSectionId,
    material::MaterialId,
    shell_section::ShellSectionId,
    visibility::LoadKind,
};

impl Viewport {
    pub(super) fn label_bytes_hint(&self) -> usize {
        let v = self.visible;
        let mut glyphs = 0usize;
        if v.nodes && v.node_labels {
            glyphs += self.geometry.nodes.lock_ref().len() * 6;
        }
        if v.frames && (v.frame_labels || v.frame_materials || v.frame_sections) {
            let per_frame = usize::from(v.frame_labels) * 8
                + usize::from(v.frame_sections) * 8
                + usize::from(v.frame_materials) * 8;
            glyphs += self.geometry.frames.lock_ref().len() * per_frame;
        }
        if v.shells && (v.shell_labels || v.shell_materials || v.shell_sections) {
            let per_shell = usize::from(v.shell_labels) * 8
                + usize::from(v.shell_sections) * 8
                + usize::from(v.shell_materials) * 8;
            glyphs += self.geometry.shells.lock_ref().len() * per_shell;
        }
        glyphs * 32
    }

    pub(super) fn for_each_label(&self, mut label: impl FnMut([f64; 3], &str, u32)) {
        let v = self.visible;
        let nodes = self.geometry.nodes.lock_ref();
        let frames = self.geometry.frames.lock_ref();
        let midpoint = |id: usize| {
            let [a, b] = frames[id].nodes.map(|i| nodes[i].position);
            std::array::from_fn(|i| (a[i] + b[i]) * 0.5)
        };
        let mut value = String::new();
        if v.nodes && v.node_labels {
            for node in nodes.iter() {
                label(node.position, &node.label, 0);
            }
        }
        let need_materials = (v.frames && v.frame_materials) || (v.shells && v.shell_materials);
        let materials = need_materials.then(|| self.materials.lock_ref());
        let mat_names: HashMap<MaterialId, &str> = materials
            .as_ref()
            .map(|m| m.iter().map(|mat| (mat.id, mat.name.as_str())).collect())
            .unwrap_or_default();
        if v.frames && (v.frame_labels || v.frame_materials || v.frame_sections) {
            let properties = (v.frame_sections || v.frame_materials).then(|| self.frame_properties.lock_ref());
            let mut props = properties.as_ref().map(|p| p.iter().peekable());
            let sections = v.frame_sections.then(|| self.frame_sections.lock_ref());
            let sec_names: HashMap<FrameSectionId, &str> = sections
                .as_ref()
                .map(|s| s.iter().map(|sec| (sec.id, sec.name.as_str())).collect())
                .unwrap_or_default();
            for (id, frame) in frames.iter().enumerate() {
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
                if let Some(props) = props.as_mut() {
                    while props.peek().is_some_and(|&(&k, _)| k < id) {
                        props.next();
                    }
                    if let Some((_, property)) = props.next_if(|&(&k, _)| k == id) {
                        if v.frame_sections
                            && let Some(sec_id) = property.section
                            && let Some(name) = sec_names.get(&sec_id)
                        {
                            append(name);
                        }
                        if v.frame_materials
                            && let Some(mat_id) = property.material
                            && let Some(name) = mat_names.get(&mat_id)
                        {
                            append(name);
                        }
                    }
                }
                if !value.is_empty() {
                    label(midpoint(id), &value, 0);
                }
            }
        }
        if v.shells && (v.shell_labels || v.shell_materials || v.shell_sections) {
            let shells = self.geometry.shells.lock_ref();
            let properties =
                (v.shell_sections || v.shell_materials).then(|| self.shell_properties.lock_ref());
            let mut props = properties.as_ref().map(|p| p.iter().peekable());
            let sections = v.shell_sections.then(|| self.shell_sections.lock_ref());
            let sec_names: HashMap<ShellSectionId, &str> = sections
                .as_ref()
                .map(|s| s.iter().map(|sec| (sec.id, sec.name.as_str())).collect())
                .unwrap_or_default();
            for (id, shell) in shells.iter().enumerate() {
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
                if let Some(props) = props.as_mut() {
                    while props.peek().is_some_and(|&(&k, _)| k < id) {
                        props.next();
                    }
                    if let Some((_, property)) = props.next_if(|&(&k, _)| k == id) {
                        if v.shell_sections
                            && let Some(sec_id) = property.section
                            && let Some(name) = sec_names.get(&sec_id)
                        {
                            append(name);
                        }
                        if v.shell_materials
                            && let Some(mat_id) = property.material
                            && let Some(name) = mat_names.get(&mat_id)
                        {
                            append(name);
                        }
                    }
                }
                if !value.is_empty() {
                    label(shell.corner_average(&nodes), &value, 0);
                }
            }
        }
        if v.loads && v.values && v.load_axis.is_some() {
            let loads = self.loads.lock_ref();
            let selected = *self.displayed_case.lock_ref();
            if let Some(case) = super::super::super::visible_case(&loads, selected) {
                match v.load_kind {
                    LoadKind::Node => {
                        for (&id, load) in case.nodal_loads.iter() {
                            if (0..6).any(|i| v.shows_load_axis(load.coord, i % 3) && load.get(i) != 0.0) {
                                value.clear();
                                value.push_str(&case.name);
                                for (i, axis) in load.coord.nodal_labels().iter().enumerate() {
                                    let unit = if i < 3 { "kN" } else { "kN·m" };
                                    if v.shows_load_axis(load.coord, i % 3) {
                                        component(&mut value, axis, load.get(i), unit);
                                    }
                                }
                                label(nodes[id].position, &value, 1);
                            }
                        }
                    }
                    LoadKind::Frame => {
                        for (&id, load) in case.frame_loads.iter() {
                            if (0..3).any(|i| v.shows_load_axis(load.coord, i) && load.get(i) != 0.0) {
                                value.clear();
                                let _ = write!(value, "{} ({})", case.name, load.coord);
                                for (i, axis) in load.coord.frame_labels().iter().enumerate() {
                                    if v.shows_load_axis(load.coord, i) {
                                        component(&mut value, axis, load.get(i), "kN/m");
                                    }
                                }
                                label(midpoint(id), &value, 1);
                            }
                        }
                    }
                    LoadKind::Shell => {
                        let shells = self.geometry.shells.lock_ref();
                        for (&id, load) in case.shell_loads.iter() {
                            if let Some((i, pressure)) = super::super::loads::shell_component(load, v.load_axis) {
                                value.clear();
                                let _ = write!(value, "{} ({})", case.name, load.coord);
                                component(&mut value, load.coord.shell_labels()[i], pressure, "kN/m²");
                                label(shells[id].corner_average(&nodes), &value, 1);
                            }
                        }
                    }
                }
            }
        }
    }
}

fn component(text: &mut String, axis: &str, value: f64, unit: &str) {
    if value != 0.0 {
        let _ = write!(text, "  {axis} {value} {unit}");
    }
}
