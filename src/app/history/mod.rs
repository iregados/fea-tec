mod division;
mod move_merge;
mod store;

pub(crate) use store::Store;
use move_merge::MoveMerge;

use std::collections::BTreeMap;

use super::App;
use crate::models::{
    frame_property::FrameProperty,
    geometry::{DeletedGeometry, Positions, Shell, ShellContext},
    load::{DeletedLoads, FrameLoad, LoadCaseId, LoadState, NodalLoad, ShellLoad},
    material::Material,
    restraint::{Restraint, RestraintMap},
    frame_section::FrameSection,
    shell_property::ShellProperty,
    shell_section::ShellSectionLibrary,
};

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Size {
    nodes: usize,
    pub(super) frames: usize,
    pub(super) shells: usize,
}

#[derive(Default, PartialEq)]
pub(super) struct PropertySnapshot {
    pub(super) positions: Positions,
    pub(super) node_label: Option<(usize, String)>,
    pub(super) frame_label: Option<(usize, String)>,
    pub(super) node_axes: BTreeMap<usize, [f64; 3]>,
    pub(super) frame_axes: BTreeMap<usize, ([usize; 2], f64)>,
    pub(super) restraints: BTreeMap<usize, Option<Restraint>>,
    pub(super) frame_properties: BTreeMap<usize, Option<FrameProperty>>,
    pub(super) shell_properties: BTreeMap<usize, Option<ShellProperty>>,
    pub(super) shells: BTreeMap<usize, Shell>,
    pub(super) nodal_loads: BTreeMap<LoadCaseId, BTreeMap<usize, Option<NodalLoad>>>,
    pub(super) frame_loads: BTreeMap<LoadCaseId, BTreeMap<usize, Option<FrameLoad>>>,
    pub(super) shell_loads: BTreeMap<LoadCaseId, BTreeMap<usize, Option<ShellLoad>>>,
}

pub(super) struct Removed {
    geometry: DeletedGeometry,
    frame_properties: BTreeMap<usize, FrameProperty>,
    shell_properties: BTreeMap<usize, ShellProperty>,
    restraints: RestraintMap,
    loads: Vec<DeletedLoads>,
}

pub(super) enum Edit {
    Creation { before: Size, after: Size },
    Restore { expected: Size, removed: Box<Removed> },
    Delete { expected: Size, nodes: Vec<usize>, frames: Vec<usize>, shells: Vec<usize> },
    Positions { current: Positions, target: Positions },
    MoveMerge(Box<MoveMerge>),
    Division(Box<division::FrameDivision>),
    Properties { expected: Size, before: Box<PropertySnapshot>, after: Box<PropertySnapshot> },
    Materials {
        materials: Vec<Material>,
        frame_properties: BTreeMap<usize, FrameProperty>,
        shell_properties: BTreeMap<usize, ShellProperty>,
    },
    FrameSections { frame_sections: Vec<FrameSection>, frame_properties: BTreeMap<usize, FrameProperty> },
    ShellSections { shell_sections: ShellSectionLibrary, shell_properties: BTreeMap<usize, ShellProperty> },
    Loads(LoadState),
}

impl App {
    pub(crate) fn history_availability(&self) -> (bool, bool) {
        self.history.availability()
    }

    pub(crate) fn model_revision(&self) -> u64 {
        self.history.revision()
    }

    pub(super) fn record_edit(&self, edit: Edit) {
        self.clear_results();
        self.history.record(edit);
    }

    pub(super) fn geometry_size(&self) -> Size {
        let geometry = self.model.geometry();
        Size {
            nodes: geometry.nodes.lock_ref().len(),
            frames: geometry.frames.lock_ref().len(),
            shells: geometry.shells.lock_ref().len(),
        }
    }

    pub(crate) fn record_creation(&self, create: impl FnOnce()) {
        let before = self.geometry_size();
        create();
        self.record_added(before);
    }

    pub(super) fn record_added(&self, before: Size) {
        let after = self.geometry_size();
        if before != after {
            self.record_edit(Edit::Creation { before, after });
        }
    }

    pub(super) fn record_positions(&self, before: Positions, after: Positions) {
        if before != after {
            self.record_edit(Edit::Positions { current: after, target: before });
        }
    }

    pub(crate) fn undo(&self) {
        if let Err(error) = self.history.undo(|edit| self.reverse(edit)) {
            self.notifications.error(error);
        }
    }

    pub(crate) fn redo(&self) {
        if let Err(error) = self.history.redo(|edit| self.reverse(edit)) {
            self.notifications.error(error);
        }
    }

    pub(super) fn remove_geometry(&self, nodes: &[usize], frames: &[usize], shells: &[usize]) -> Option<Edit> {
        let geometry = self.model.delete(nodes, frames, shells);
        if geometry.is_empty() {
            return None;
        }
        let removed = Box::new(self.remove_assignments(geometry));
        self.geometry_reindexed();
        Some(Edit::Restore { expected: self.geometry_size(), removed })
    }

    fn remove_assignments(&self, geometry: DeletedGeometry) -> Removed {
        let nodes = &geometry.node_indices;
        Removed {
            frame_properties: self.frame_properties.remove_frames(&geometry.frame_indices),
            shell_properties: self.shell_properties.remove_shells(&geometry.shell_indices),
            restraints: self.restraints.remove_nodes(nodes),
            loads: self.loads.remove_geometry(nodes, &geometry.frame_indices, &geometry.shell_indices),
            geometry,
        }
    }

    fn restore_removed(&self, removed: &mut Removed) -> Result<(), &'static str> {
        let (nodes, frames, shells) = self.model.restore_deleted(&removed.geometry)?;
        let materials_ref = self.materials.items();
        let materials = materials_ref.lock_ref();
        self.frame_properties.restore_frames(
            &frames,
            &mut removed.frame_properties,
            &materials,
            &self.frame_sections.items().lock_ref(),
        );
        self.shell_properties.restore_shells(
            &shells,
            &mut removed.shell_properties,
            &materials,
            &self.shell_sections.lock_ref(),
        );
        self.restraints.restore_nodes(&nodes, &removed.restraints);
        self.loads.restore_geometry(&nodes, &frames, &shells, &removed.loads);
        Ok(())
    }

    fn reverse(&self, edit: &mut Edit) -> Result<(), &'static str> {
        match edit {
            Edit::Positions { current, target } => {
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
                self.model.restore_positions(current, target, &shells_ctx)?;
                std::mem::swap(current, target);
                self.properties.selection_changed();
                self.selection.cancel();
                self.cancel_transform();
            }
            Edit::MoveMerge(move_merge) => {
                self.reverse_move_merge(move_merge)?;
            }
            Edit::Division(edit) => self.reverse_division(edit)?,
            Edit::Creation { before, after } if self.geometry_size() == *after => {
                let nodes: Vec<_> = (before.nodes..after.nodes).collect();
                let frames: Vec<_> = (before.frames..after.frames).collect();
                let shells: Vec<_> = (before.shells..after.shells).collect();
                *edit = self.remove_geometry(&nodes, &frames, &shells)
                    .ok_or("Cannot undo creation because the geometry has changed.")?;
            }
            Edit::Delete { expected, nodes, frames, shells } if self.geometry_size() == *expected => {
                *edit = self.remove_geometry(nodes, frames, shells)
                    .ok_or("Cannot redo deletion because the geometry has changed.")?;
            }
            Edit::Restore { expected, removed } if self.geometry_size() == *expected => {
                self.restore_removed(removed)?;
                self.geometry_reindexed();
                *edit = Edit::Delete {
                    expected: self.geometry_size(),
                    nodes: std::mem::take(&mut removed.geometry.node_indices),
                    frames: std::mem::take(&mut removed.geometry.frame_indices),
                    shells: std::mem::take(&mut removed.geometry.shell_indices),
                };
            }
            Edit::Creation { .. } | Edit::Restore { .. } | Edit::Delete { .. } => {
                return Err("Cannot restore the edit because the geometry has changed.");
            }
            Edit::Properties { expected, before, after } => {
                if self.geometry_size() != *expected {
                    return Err("Cannot restore properties because the geometry has changed.");
                }
                if !after.shell_loads.is_empty() {
                    let state = self.loads.state();
                    let loads = state.lock_ref();
                    for (&id, entries) in &after.shell_loads {
                        let case = loads.case(id).ok_or("The shell load case no longer exists.")?;
                        if entries.iter().any(|(i, value)| case.shell_loads.get(i) != value.as_ref()) {
                            return Err("Cannot restore properties because shell loads have changed.");
                        }
                    }
                }
                if !after.shells.is_empty() {
                    let geometry = self.model.geometry();
                    let shells = geometry.shells.lock_ref();
                    if after.shells.iter().any(|(&i, shell)| shells.get(i) != Some(shell)) {
                        return Err("Cannot restore properties because the shells have changed.");
                    }
                }
                if !before.positions.is_empty() {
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
                    self.model.restore_positions(&after.positions, &before.positions, &shells_ctx)?;
                }
                if let Some((index, label)) = &before.node_label {
                    self.model.restore_node_label(*index, label.clone());
                }
                if let Some((index, label)) = &before.frame_label {
                    self.model.restore_frame_label(*index, label.clone());
                }
                self.model.apply_shell_properties(&before.shells);
                self.model.restore_node_axes(&before.node_axes);
                self.model.restore_frame_axes(&before.frame_axes);
                self.restraints.restore_entries(&before.restraints);
                self.frame_properties.restore_entries(&before.frame_properties);
                self.shell_properties.restore_entries(&before.shell_properties);
                for (&case, entries) in &before.nodal_loads {
                    self.loads.restore_nodal(case, entries);
                }
                for (&case, entries) in &before.frame_loads {
                    self.loads.restore_frame(case, entries);
                }
                for (&case, entries) in &before.shell_loads {
                    self.loads.restore_shell(case, entries);
                }
                std::mem::swap(before, after);
                self.properties.selection_changed();
            }
            Edit::Materials { materials, frame_properties, shell_properties } => {
                let current_materials = self.materials.items().get_cloned();
                let current_props = self.frame_properties.items().get_cloned();
                let current_shell_props = self.shell_properties.items().get_cloned();
                let ids: Vec<_> = materials.iter().map(|m| m.id).collect();
                self.materials.replace(std::mem::replace(materials, current_materials));
                self.frame_properties.replace(std::mem::replace(frame_properties, current_props));
                self.shell_properties.replace(std::mem::replace(shell_properties, current_shell_props));
                self.properties.retain_materials(&ids);
            }
            Edit::FrameSections { frame_sections, frame_properties } => {
                let current_sections = self.frame_sections.items().get_cloned();
                let current_props = self.frame_properties.items().get_cloned();
                let ids: Vec<_> = frame_sections.iter().map(|s| s.id).collect();
                self.frame_sections.replace(std::mem::replace(frame_sections, current_sections));
                self.frame_properties.replace(std::mem::replace(frame_properties, current_props));
                self.properties.retain_frame_sections(&ids);
            }
            Edit::ShellSections { shell_sections, shell_properties } => {
                let current_sections = self.shell_sections.get_cloned();
                let current_props = self.shell_properties.items().get_cloned();
                self.shell_sections.set(std::mem::replace(shell_sections, current_sections));
                self.shell_properties.replace(std::mem::replace(shell_properties, current_props));
                self.properties.retain_shell_sections(&self.shell_sections.lock_ref());
            }
            Edit::Loads(saved) => {
                let current = self.loads.state().get_cloned();
                let ids: Vec<_> = saved.cases.iter().map(|c| c.id).collect();
                self.loads.replace(std::mem::replace(saved, current));
                self.properties.retain_load_cases(&ids);
                self.display.retain_load_cases(&ids);
            }
        }
        self.model.cancel_creation();
        self.clear_results();
        Ok(())
    }
}
