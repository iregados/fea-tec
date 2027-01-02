use super::{Edits, LoadCaseId, LoadCoordSystem, ViewModel};
use crate::app::state::{LoadCase, LoadsState};

pub(crate) struct LoadEdits<const N: usize> {
    pub(crate) coord: Option<LoadCoordSystem>,
    pub(crate) fields: [Option<String>; N],
}

impl<const N: usize> Default for LoadEdits<N> {
    fn default() -> Self {
        Self { coord: None, fields: std::array::from_fn(|_| None) }
    }
}

impl ViewModel {
    pub(crate) fn retain_load_case(&mut self, loads: &LoadsState) {
        if let Some(id) = self.properties.load_case && !loads.contains(id) {
            self.properties.load_case = None;
            self.properties.edits.node = None;
            self.properties.edits.frame = None;
            self.properties.edits.shell = None;
            self.properties.edits.error = None;
        }
    }

    pub(crate) fn active_case<'a>(&self, loads: &'a LoadsState) -> &'a LoadCase {
        self.properties.load_case
            .and_then(|id| loads.get(id))
            .unwrap_or_else(|| loads.values().next().expect("DEAD load case is always present"))
    }

    pub(super) fn set_load_case(&mut self, id: LoadCaseId) {
        if self.properties.load_case != Some(id) {
            self.properties.load_case = Some(id);
            self.properties.edits = Edits::default();
        }
        self.properties.edits.error = None;
    }

    pub(super) fn set_node_coord(&mut self, case: LoadCaseId, coord: LoadCoordSystem) {
        self.set_load_case(case);
        self.properties.edits.node.get_or_insert_default().coord = Some(coord);
    }

    pub(super) fn edit_node_load(&mut self, case: LoadCaseId, index: usize, value: String) {
        self.set_load_case(case);
        self.properties.edits.node.get_or_insert_default().fields[index] = Some(value);
    }

    pub(super) fn set_frame_coord(&mut self, case: LoadCaseId, coord: LoadCoordSystem) {
        self.set_load_case(case);
        self.properties.edits.frame.get_or_insert_default().coord = Some(coord);
    }

    pub(super) fn edit_frame_load(&mut self, case: LoadCaseId, index: usize, value: String) {
        self.set_load_case(case);
        self.properties.edits.frame.get_or_insert_default().fields[index] = Some(value);
    }

    pub(super) fn set_shell_coord(&mut self, case: LoadCaseId, coord: LoadCoordSystem) {
        self.set_load_case(case);
        self.properties.edits.shell.get_or_insert_default().coord = Some(coord);
    }

    pub(super) fn edit_shell_load(&mut self, case: LoadCaseId, index: usize, value: String) {
        self.set_load_case(case);
        self.properties.edits.shell.get_or_insert_default().fields[index] = Some(value);
    }
}
