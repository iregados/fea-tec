use std::collections::BTreeMap;

use super::super::App;
use super::super::history::Edit;
use crate::features::properties_panel::LoadEdit;
use crate::models::load::{FrameLoad, FrameLoadPatch, LoadCaseId, LoadName, NodalLoad, NodalLoadPatch, ShellLoad, ShellLoadPatch};

impl App {
    pub(crate) fn commit_load_names(&self, names: &[LoadName]) {
        let old_state = self.loads.state().get_cloned();
        self.loads.replace_names(names);
        let ids: Vec<_> = names.iter().map(|item| item.id).collect();
        self.properties.retain_load_cases(&ids);
        self.display.retain_load_cases(&ids);
        if old_state != *self.loads.state().lock_ref() {
            self.record_edit(Edit::Loads(old_state));
        }
    }

    pub(super) fn apply_nodal_loads(
        &self,
        nodes: &[usize],
        edits: &[(LoadCaseId, LoadEdit<NodalLoadPatch>)],
    ) {
        for &(case, edit) in edits {
            match edit {
                LoadEdit::Set(load) => self.loads.assign_nodal(case, nodes, load),
                LoadEdit::Clear => self.loads.clear_nodal(case, nodes),
            }
        }
    }

    pub(super) fn apply_frame_loads(
        &self,
        frames: &[usize],
        edits: &[(LoadCaseId, LoadEdit<FrameLoadPatch>)],
    ) {
        for &(case, edit) in edits {
            match edit {
                LoadEdit::Set(load) => self.loads.assign_frame(case, frames, load),
                LoadEdit::Clear => self.loads.clear_frame(case, frames),
            }
        }
    }

    pub(super) fn apply_shell_loads(
        &self,
        shells: &[usize],
        edits: &[(LoadCaseId, LoadEdit<ShellLoadPatch>)],
    ) {
        for &(case, edit) in edits {
            match edit {
                LoadEdit::Set(load) => self.loads.assign_shell(case, shells, load),
                LoadEdit::Clear => self.loads.clear_shell(case, shells),
            }
        }
    }

    pub(super) fn snapshot_nodal_loads(
        &self,
        nodes: &[usize],
        edits: &[(LoadCaseId, LoadEdit<NodalLoadPatch>)],
    ) -> BTreeMap<LoadCaseId, BTreeMap<usize, Option<NodalLoad>>> {
        edits
            .iter()
            .map(|&(case, _)| (case, self.loads.snapshot_nodal(case, nodes)))
            .collect()
    }

    pub(super) fn snapshot_frame_loads(
        &self,
        frames: &[usize],
        edits: &[(LoadCaseId, LoadEdit<FrameLoadPatch>)],
    ) -> BTreeMap<LoadCaseId, BTreeMap<usize, Option<FrameLoad>>> {
        edits
            .iter()
            .map(|&(case, _)| (case, self.loads.snapshot_frame(case, frames)))
            .collect()
    }

    pub(super) fn snapshot_shell_loads(
        &self,
        shells: &[usize],
        edits: &[(LoadCaseId, LoadEdit<ShellLoadPatch>)],
    ) -> BTreeMap<LoadCaseId, BTreeMap<usize, Option<ShellLoad>>> {
        edits
            .iter()
            .map(|&(case, _)| (case, self.loads.snapshot_shell(case, shells)))
            .collect()
    }
}
