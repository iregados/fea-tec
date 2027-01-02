use crate::app::{App, Signal, ViewModels};
use crate::core::data::{project, read_case};
use crate::features::output::{deformed_shape, frame_diagram, shell_diagram};
use crate::features::{
    action_toolbar, app_bar, cad_view, frame_section, load, material, notification,
    project_file, properties_panel, run_modal, run_report, transform, tree_panel,
    viewport_display,
};
use crate::main_window;

/// Restore window settings and prepare application startup.
pub(crate) fn startup() -> (iced::window::Settings, impl Fn() -> (App, iced::Task<Signal>)) {
    let window = main_window::ViewModel::restore(
        main_window::LayoutStorage::local(),
        |message| eprintln!("{message}"),
    );
    (window.settings(), move || boot(window.clone()))
}

/// Supply the application with its view models and solver launcher.
fn boot(window: main_window::ViewModel) -> (App, iced::Task<Signal>) {
    let storage = project_file::ProjectStorage {
        pick_open: project_file::pick_open_path,
        pick_save: project_file::pick_save_path,
        exists: std::path::Path::try_exists,
        read: project::read_json,
        write: project::write_json,
        encode: project::encode_model,
        saved_model: project::saved_model,
    };
    let views = ViewModels {
        notifications: notification::ViewModel::default(),
        window,
        material_form: material::ViewModel::default(),
        frame_section_form: frame_section::ViewModel::new(),
        shell_section_form: crate::features::shell_section::ViewModel::default(),
        load_form: load::ViewModel::default(),
        run_form: run_modal::ViewModel::default(),
        run_report: run_report::ViewModel::default(),
        deformed_shape: deformed_shape::ViewModel::new(read_case),
        frame_diagram: frame_diagram::ViewModel::new(read_case),
        shell_diagram: shell_diagram::ViewModel::new(read_case),
        bar: app_bar::ViewModel::default(),
        tools: action_toolbar::ViewModel::default(),
        tree: tree_panel::ViewModel::default(),
        properties: properties_panel::ViewModel::default(),
        cad: cad_view::ViewModel::default(),
        display: viewport_display::ViewModel::default(),
        transform: transform::ViewModel::default(),
        project_file: project_file::ViewModel::new(storage),
    };
    App::new(views, crate::core::data::ResultFiles::local(), crate::core::data::launch_solver)
}
