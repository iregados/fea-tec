use crate::app::{App, Signal};
use crate::core::data::{project, read_case};
use crate::features::output::{deformed_shape, frame_diagram, shell_diagram};
use crate::features::{frame_section, model_locker, notification, project_file, run_modal};
use crate::main_window;

pub(crate) fn startup() -> (iced::window::Settings, impl Fn() -> (App, iced::Task<Signal>)) {
    let window = main_window::ViewModel::restore(
        main_window::LayoutStorage::local(),
        |message| eprintln!("{message}"),
    );
    (window.settings(), move || boot(window.clone()))
}

fn boot(window: main_window::ViewModel) -> (App, iced::Task<Signal>) {
    let notifications = notification::ViewModel::default();
    let storage = project_file::ProjectStorage {
        pick_open: project_file::pick_open_path,
        pick_save: project_file::pick_save_path,
        exists: std::path::Path::try_exists,
        read: project::read_json,
        write: project::write_json,
        encode: project::encode_model,
        saved_model: project::saved_model,
    };
    App::new(
        window,
        notifications,
        project_file::ViewModel::new(storage),
        frame_section::ViewModel::new(),
        model_locker::ViewModel::new(model_locker::ResultFiles::local()),
        run_modal::ViewModel::new(run_modal::launch),
        (
            deformed_shape::ViewModel::new(read_case),
            frame_diagram::ViewModel::new(read_case),
            shell_diagram::ViewModel::new(read_case),
        ),
    )
}
