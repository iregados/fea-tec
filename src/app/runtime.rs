use std::sync::Arc;

use iced::Task;

use super::signals::Signal;
use crate::app::state::{
    AssignmentsState, CreationState, DefinitionsState, GeometryState, OverlayState, SelectionState,
};
use crate::edit::History;
use crate::features::output::{deformed_shape, frame_diagram, shell_diagram};
use crate::features::{
    action_toolbar, app_bar, cad_view, frame_section, load, material, notification,
    project_file, properties_panel, run_modal, run_report, transform, tree_panel,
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
    pub(super) launch_solver: crate::core::data::LaunchSolver,
    pub(crate) run_report: run_report::ViewModel,
    pub(super) result_files: crate::core::data::ResultFiles,
    pub(super) locked_result: Option<crate::core::domain::model_lock::ResultFile>,
    pub(super) result_pending: bool,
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
    pub(super) selection: SelectionState,
    pub(crate) transform: transform::ViewModel,
    pub(crate) project_file: project_file::ViewModel,
}

/// ViewModels supplied by composition at startup and owned by the running app.
pub(crate) struct ViewModels {
    pub(crate) notifications: notification::ViewModel,
    pub(crate) window: main_window::ViewModel,
    pub(crate) material_form: material::ViewModel,
    pub(crate) frame_section_form: frame_section::ViewModel,
    pub(crate) shell_section_form: crate::features::shell_section::ViewModel,
    pub(crate) load_form: load::ViewModel,
    pub(crate) run_form: run_modal::ViewModel,
    pub(crate) run_report: run_report::ViewModel,
    pub(crate) deformed_shape: deformed_shape::ViewModel,
    pub(crate) frame_diagram: frame_diagram::ViewModel,
    pub(crate) shell_diagram: shell_diagram::ViewModel,
    pub(crate) bar: app_bar::ViewModel,
    pub(crate) tools: action_toolbar::ViewModel,
    pub(crate) tree: tree_panel::ViewModel,
    pub(crate) properties: properties_panel::ViewModel,
    pub(crate) cad: cad_view::ViewModel,
    pub(crate) display: viewport_display::ViewModel,
    pub(crate) transform: transform::ViewModel,
    pub(crate) project_file: project_file::ViewModel,
}

impl App {
    /// Initialize the application and the live project stores.
    pub(crate) fn new(
        views: ViewModels,
        result_files: crate::core::data::ResultFiles,
        launch_solver: crate::core::data::LaunchSolver,
    ) -> (Self, Task<Signal>) {
        let app = Self {
            window: views.window,
            notifications: views.notifications,
            project_file: views.project_file,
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
            material_form: views.material_form,
            frame_section_form: views.frame_section_form,
            shell_section_form: views.shell_section_form,
            load_form: views.load_form,
            run_form: views.run_form,
            launch_solver,
            run_report: views.run_report,
            result_files,
            locked_result: None,
            result_pending: false,
            deformed_shape: views.deformed_shape,
            frame_diagram: views.frame_diagram,
            shell_diagram: views.shell_diagram,
            bar: views.bar,
            tools: views.tools,
            tree: views.tree,
            properties: views.properties,
            cad: views.cad,
            display: views.display,
            overlay: OverlayState::None,
            selection: SelectionState::default(),
            transform: views.transform,
        };
        let initial = crate::core::theme::SystemTheme::initial().map(Signal::ThemeChanged);
        (app, initial)
    }
}
