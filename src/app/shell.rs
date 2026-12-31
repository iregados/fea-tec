use std::sync::Arc;

use iced::Task;

use super::{overlay, signals::Signal};
use crate::edit::History;
use crate::models::geometry::PendingFrame;
use crate::models::state::{
    AssignmentsState, CreationState, DefinitionsState, GeometryState, ModelState, SettingsState,
    ViewportState,
};
use crate::models::utils::NodeId;
use crate::models::viewport::ViewportCursor;

use crate::features::output::{deformed_shape, frame_diagram, shell_diagram};
use crate::features::{
    action_toolbar, app_bar, cad_view, frame_section, load, material,
    model_locker, notification, project_file, properties_panel, run_modal, run_report, selection,
    transform, tree_panel, viewport_display,
};
use crate::main_window;

pub(crate) struct App {
    pub(crate) notifications: notification::ViewModel,
    pub(crate) window: main_window::ViewModel,
    pub(crate) theme: crate::core::theme::SystemTheme,
    pub(super) geometry: GeometryState,
    pub(super) definitions: DefinitionsState,
    pub(super) assignments: AssignmentsState,
    pub(super) creation: CreationState,
    pub(super) cursor: Option<ViewportCursor>,
    pub(super) history: History,
    pub(crate) material_form: material::ViewModel,
    pub(crate) frame_section_form: frame_section::ViewModel,
    pub(crate) shell_section_form: crate::features::shell_section::ViewModel,
    pub(crate) load_form: load::ViewModel,
    pub(crate) run_form: run_modal::ViewModel,
    pub(crate) run_report: run_report::ViewModel,
    pub(crate) locker: model_locker::ViewModel,
    pub(crate) deformed_shape: deformed_shape::ViewModel,
    pub(crate) frame_diagram: frame_diagram::ViewModel,
    pub(crate) shell_diagram: shell_diagram::ViewModel,
    pub(crate) bar: app_bar::ViewModel,
    pub(crate) tools: action_toolbar::ViewModel,
    pub(crate) tree: tree_panel::ViewModel,
    pub(crate) properties: properties_panel::ViewModel,
    pub(crate) cad: cad_view::ViewModel,
    pub(crate) display: viewport_display::ViewModel,
    pub(crate) overlays: overlay::Overlays,
    pub(crate) selection: selection::ViewModel,
    pub(crate) transform: transform::ViewModel,
    pub(crate) project_file: project_file::ViewModel,
}

impl App {
    /// Initialize the shell and the live project stores.
    pub(crate) fn new(
        window: main_window::ViewModel,
        notifications: notification::ViewModel,
        project_file: project_file::ViewModel,
        frame_section_form: frame_section::ViewModel,
        locker: model_locker::ViewModel,
        run_form: run_modal::ViewModel,
        (deformed_shape, frame_diagram, shell_diagram): (
            deformed_shape::ViewModel,
            frame_diagram::ViewModel,
            shell_diagram::ViewModel,
        ),
    ) -> (Self, Task<Signal>) {
        let app = Self {
            window,
            notifications,
            project_file,
            theme: Default::default(),
            geometry: GeometryState {
                nodes: Default::default(),
                frames: Default::default(),
                shells: Default::default(),
            },
            definitions: DefinitionsState {
                materials: Default::default(),
                frame_sections: Default::default(),
                shell_sections: Default::default(),
            },
            assignments: AssignmentsState {
                restraints: Default::default(),
                frame_assignments: Default::default(),
                shell_assignments: Default::default(),
                loads: Arc::new(crate::core::domain::load::case::default_cases()),
            },
            creation: CreationState {
                node: Default::default(),
                frame: Default::default(),
                shell: Default::default(),
            },
            cursor: None,
            history: Default::default(),
            material_form: Default::default(),
            frame_section_form,
            shell_section_form: Default::default(),
            load_form: Default::default(),
            run_form,
            run_report: Default::default(),
            locker,
            deformed_shape,
            frame_diagram,
            shell_diagram,
            bar: Default::default(),
            tools: Default::default(),
            tree: Default::default(),
            properties: Default::default(),
            cad: Default::default(),
            display: Default::default(),
            overlays: Default::default(),
            selection: Default::default(),
            transform: Default::default(),
        };
        let initial = crate::core::theme::SystemTheme::initial().map(Signal::ThemeChanged);
        (app, initial)
    }

    /// Read the current theme setting.
    pub(crate) fn settings(&self) -> SettingsState {
        SettingsState {
            dark: self.theme.dark(),
        }
    }

    /// Gather display values for the current viewport.
    pub(crate) fn viewport(&self) -> ViewportState {
        let overlay = self.overlays.current();
        ViewportState {
            cursor: self.cursor,
            selection_start: self.selection.selection_start(),
            visibility: self.display.visibility(overlay.loads()),
            displayed_case: self.display.displayed_case(),
            caption: None,
            node_hover_only: false,
            preview: None,
            deformed: overlay.deformed().map(|o| o.view.clone()),
            frame_force: overlay.frame_diagram().map(|o| o.view.clone()),
            shell_force: overlay.shell_diagram().map(|o| o.view.clone()),
        }
    }

    /// Update the current cursor and snap target.
    pub(crate) fn track(&mut self, cursor: Option<ViewportCursor>) {
        self.cursor = cursor;
    }

    /// Discard unfinished frame and shell picks.
    pub(crate) fn cancel_creation(&mut self) {
        self.reset_creation(None);
    }

    /// Discard picks invalidated by a removal.
    pub(super) fn clear_deleted_picks(&mut self, node_ids: &[NodeId]) {
        self.track(None);
        let start = self.creation.frame.start;
        self.reset_creation(start.filter(|id| !node_ids.contains(id)));
    }

    /// Reset placement while preserving a valid frame start.
    fn reset_creation(&mut self, start: Option<NodeId>) {
        self.creation.frame = PendingFrame { start, error: None };
        self.creation.shell.corners.clear();
        self.creation.shell.error = None;
    }

    /// Assemble the current model view from its owners.
    pub(crate) fn state(&self) -> ModelState {
        ModelState {
            revision: self.model_revision(),
            creation: self.creation.clone(),
            geometry: self.geometry.clone(),
            definitions: self.definitions.clone(),
            assignments: self.assignments.clone(),
            selection: self.selection.model(),
            viewport: self.viewport(),
        }
    }

    /// Return the active Iced theme.
    pub(crate) fn theme(&self) -> iced::Theme {
        self.theme.current()
    }

    /// Check whether a modal blocks viewport actions.
    pub(super) fn has_blocking_modal(&self) -> bool {
        self.run_form.is_open()
            || self.deformed_shape.is_open()
            || self.frame_diagram.is_open()
            || self.shell_diagram.is_open()
    }

    /// Check whether a definition editor is open.
    fn has_definition_modal(&self) -> bool {
        self.material_form.is_open() || self.frame_section_form.is_open()
            || self.shell_section_form.is_open() || self.load_form.is_open()
    }

    /// Route a shortcut when the active editor permits it.
    pub(super) fn handle_shortcut(&mut self, action: super::shortcuts::Action) -> Task<Signal> {
        if self.has_definition_modal() {
            return Task::none();
        }
        match action {
            super::shortcuts::Action::Open => self.handle_file_action(app_bar::FileAction::Open),
            super::shortcuts::Action::Save => self.handle_file_action(app_bar::FileAction::Save),
            super::shortcuts::Action::SaveAs => self.handle_file_action(app_bar::FileAction::SaveAs),
            super::shortcuts::Action::Undo if self.allow_edit() => {
                self.undo();
                Task::none()
            }
            super::shortcuts::Action::Delete if self.allow_edit() => {
                self.delete_selection();
                Task::none()
            }
            super::shortcuts::Action::Undo | super::shortcuts::Action::Delete => Task::none(),
            super::shortcuts::Action::SelectTool(tool) => {
                self.select_tool(tool);
                Task::none()
            }
        }
    }

    /// Refresh tools and selection after structural edits.
    pub(super) fn geometry_reindexed(&mut self) {
        self.cancel_transform();
        self.tree.geometry_removed();
        self.selection.clear();
        self.properties.selection_changed();
    }

    /// Close dialogs and cancel active interactions.
    pub(crate) fn close_modals(&mut self) {
        self.load_form.cancel();
        self.run_form.close();
        self.deformed_shape.close();
        self.frame_diagram.close();
        self.shell_diagram.close();
        self.material_form.cancel();
        self.frame_section_form.cancel();
        self.shell_section_form.cancel();
        self.tools.cancel();
        self.cancel_creation();
        self.selection.cancel();
        self.bar.cancel();
        self.display.close();
        self.transform.reset();
    }

    /// Invalidate analysis views and result overlays.
    pub(crate) fn clear_results(&mut self) {
        self.deformed_shape.clear();
        self.frame_diagram.clear();
        self.shell_diagram.clear();
        self.overlays.clear_results();
    }
}
