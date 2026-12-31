use super::super::domain::Popover;
use crate::models::load::LoadCaseId;
use crate::models::viewport::{LoadAxis, LoadKind, Visibility};

#[derive(Clone, Copy)]
pub(crate) enum Message {
    TogglePopover(Popover),
    Close,
    ToggleTree,
    SetVisibility(Visibility),
    ToggleLoads(bool, Option<LoadCaseId>),
    SelectLoadKind(LoadKind),
    ToggleLoadAxis(LoadAxis),
    SetLoadValues(bool),
    SelectLoadCase(LoadCaseId),
    Fold(usize),
}

pub(crate) struct ViewModel {
    popover: Option<Popover>,
    visibility: Visibility,
    displayed_case: Option<LoadCaseId>,
    collapsed: [bool; 4],
}

impl Default for ViewModel {
    fn default() -> Self {
        Self {
            popover: None,
            visibility: Visibility {
                grid: true,
                axes: true,
                nodes: true,
                node_labels: false,
                node_local_axes: false,
                restraints: true,
                frames: true,
                extruded: false,
                frame_labels: false,
                frame_local_axes: false,
                shells: true,
                shell_labels: false,
                shell_local_axes: false,
                shell_materials: false,
                shell_sections: false,
                frame_materials: false,
                frame_sections: false,
                loads: false,
                load_kind: LoadKind::Node,
                load_axis: None,
                values: false,
            },
            displayed_case: None,
            collapsed: [false; 4],
        }
    }
}

impl ViewModel {
    pub(super) fn popover(&self) -> Option<Popover> {
        self.popover
    }

    pub(crate) fn close(&mut self) {
        self.popover = None;
    }

    pub(crate) fn visibility(&self, loads: bool) -> Visibility {
        Visibility { loads, ..self.visibility }
    }

    fn set_visibility(&mut self, value: Visibility) {
        // The shell owns load visibility. Only persist local display preferences.
        self.visibility = Visibility { loads: false, ..value };
    }

    pub(crate) fn displayed_case(&self) -> Option<LoadCaseId> {
        self.displayed_case
    }

    pub(super) fn collapsed(&self, index: usize) -> bool {
        self.collapsed[index]
    }

    pub(crate) fn reset_for_model(&mut self) {
        self.displayed_case = None;
        self.popover = None;
    }

    pub(crate) fn retain_load_cases(&mut self, ids: &[LoadCaseId]) {
        if let Some(id) = self.displayed_case && !ids.contains(&id) {
            self.displayed_case = None;
        }
    }

    pub(crate) fn update(&mut self, message: Message) -> Option<bool> {
        match message {
            Message::TogglePopover(target) => {
                self.popover = (self.popover != Some(target)).then_some(target);
                None
            }
            Message::Close => {
                self.close();
                None
            }
            Message::ToggleTree => None,
            Message::SetVisibility(value) => {
                self.set_visibility(value);
                None
            }
            Message::ToggleLoads(visible, first_case) => {
                let show = !visible;
                if show && let Some(id) = first_case && self.displayed_case.is_none() {
                    self.displayed_case = Some(id);
                }
                Some(show)
            }
            Message::SelectLoadKind(load_kind) => {
                self.set_visibility(Visibility { load_kind, ..self.visibility });
                Some(true)
            }
            Message::ToggleLoadAxis(axis) => {
                let load_axis = (self.visibility.load_axis != Some(axis)).then_some(axis);
                self.set_visibility(Visibility { load_axis, ..self.visibility });
                load_axis.is_some().then_some(true)
            }
            Message::SetLoadValues(values) => {
                self.set_visibility(Visibility { values, ..self.visibility });
                None
            }
            Message::SelectLoadCase(id) => {
                self.displayed_case = Some(id);
                Some(true)
            }
            Message::Fold(index) => {
                self.collapsed[index] ^= true;
                None
            }
        }
    }
}
