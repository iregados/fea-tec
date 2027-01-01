use std::sync::Arc;

use iced::Task;

use super::signals::Signal;
use crate::app::state::{
    AssignmentsState, CreationState, DefinitionsState, GeometryState, OverlayState,
};
use crate::edit::History;
use crate::features::output::{deformed_shape, frame_diagram, shell_diagram};
use crate::features::{
    action_toolbar, app_bar, cad_view, frame_section, load, material, model_locker, notification,
    project_file, properties_panel, run_modal, run_report, selection, transform, tree_panel,
    viewport_display,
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
    pub(super) overlay: OverlayState,
    pub(crate) selection: selection::ViewModel,
    pub(crate) transform: transform::ViewModel,
    pub(crate) project_file: project_file::ViewModel,
}

impl App {
    /// Initialize the application and the live project stores.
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
            overlay: OverlayState::None,
            selection: Default::default(),
            transform: Default::default(),
        };
        let initial = crate::core::theme::SystemTheme::initial().map(Signal::ThemeChanged);
        (app, initial)
    }
}
