use super::super::domain::{DisplaySection, Popover};
use crate::app::state::{LoadAxis, LoadCaseId, LoadKind, Visibility};

#[derive(Clone, Copy)]
pub(crate) enum Message {
    TogglePopover(Popover),
    Close,
    ToggleTree,
    SetVisibility(Visibility),
    ToggleLoads(bool, Option<LoadCaseId>),
    SelectLoadKind(LoadKind, Option<LoadCaseId>),
    ToggleLoadAxis(LoadAxis, Option<LoadCaseId>),
    SetLoadValues(bool),
    SelectLoadCase(LoadCaseId),
    Fold(DisplaySection),
}

pub(crate) struct ViewModel {
    popover: Option<Popover>,
    visibility: Visibility,
    displayed_case: Option<LoadCaseId>,
    collapsed: [bool; 4],
}

impl Default for ViewModel {
    /// Build default viewport display preferences with all sections expanded.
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
    /// Return the currently open popover, if any.
    pub(super) fn active_popover(&self) -> Option<Popover> {
        self.popover
    }

    /// Close any open display or load popover.
    pub(crate) fn close_popover(&mut self) {
        self.popover = None;
    }

    /// Return current visibility with shell-owned load overlay state applied.
    pub(crate) fn visibility(&self, loads: bool) -> Visibility {
        Visibility { loads, ..self.visibility }
    }

    /// Persist local display preferences without overriding shell-owned load visibility.
    fn set_visibility(&mut self, value: Visibility) {
        self.visibility = Visibility { loads: false, ..value };
    }

    /// Return the currently selected load case for overlay rendering.
    pub(crate) fn displayed_case(&self) -> Option<LoadCaseId> {
        self.displayed_case
    }

    /// Report whether the given display section is collapsed.
    pub(super) fn is_section_collapsed(&self, section: DisplaySection) -> bool {
        self.collapsed[section.index()]
    }

    /// Select a fallback load case when none is currently active.
    fn ensure_displayed_case(&mut self, fallback: Option<LoadCaseId>) {
        if self.displayed_case.is_none() {
            self.displayed_case = fallback;
        }
    }

    /// Clear transient load case and popover state when switching models.
    pub(crate) fn reset_for_model(&mut self) {
        self.displayed_case = None;
        self.popover = None;
    }

    /// Keep the active load case valid after load case edits or deletions.
    pub(crate) fn retain_load_cases(&mut self, ids: &[LoadCaseId]) {
        if let Some(id) = self.displayed_case && !ids.contains(&id) {
            self.displayed_case = ids.first().copied();
        }
    }

    /// Apply a UI message and return whether the load overlay should be shown.
    pub(crate) fn handle_message(&mut self, message: Message) -> Option<bool> {
        match message {
            Message::TogglePopover(target) => {
                self.popover = (self.popover != Some(target)).then_some(target);
                None
            }
            Message::Close => {
                self.close_popover();
                None
            }
            Message::ToggleTree => None,
            Message::SetVisibility(value) => {
                self.set_visibility(value);
                None
            }
            Message::ToggleLoads(visible, first_case) => {
                let show = !visible;
                if show {
                    self.ensure_displayed_case(first_case);
                }
                Some(show)
            }
            Message::SelectLoadKind(load_kind, first_case) => {
                self.set_visibility(Visibility { load_kind, ..self.visibility });
                self.ensure_displayed_case(first_case);
                Some(true)
            }
            Message::ToggleLoadAxis(axis, first_case) => {
                let load_axis = (self.visibility.load_axis != Some(axis)).then_some(axis);
                self.set_visibility(Visibility { load_axis, ..self.visibility });
                if load_axis.is_some() {
                    self.ensure_displayed_case(first_case);
                    Some(true)
                } else {
                    None
                }
            }
            Message::SetLoadValues(values) => {
                self.set_visibility(Visibility { values, ..self.visibility });
                None
            }
            Message::SelectLoadCase(id) => {
                self.displayed_case = Some(id);
                Some(true)
            }
            Message::Fold(section) => {
                self.collapsed[section.index()] ^= true;
                None
            }
        }
    }
}
