use crate::app::{App, AppInputs};
use crate::core::data::{project, read_case};
use crate::core::notification::Notifications;
use crate::features::output::{deformed_shape, frame_diagram, shell_diagram};
use crate::features::{frame_section, model_locker, project_file, run_modal};
use crate::main_window;

pub(crate) fn startup() -> (iced::window::Settings, impl Fn() -> (App, iced::Task<()>)) {
    let notifications = Notifications::default();
    let window = main_window::ViewModel::restore(main_window::LayoutStorage::local(), &notifications);
    (window.settings(), move || boot(window.clone(), notifications.clone()))
}

fn boot(window: main_window::ViewModel, notifications: Notifications) -> (App, iced::Task<()>) {
    let storage = project_file::ProjectStorage {
        pick_open: project_file::pick_open_path,
        pick_save: project_file::pick_save_path,
        exists: std::path::Path::try_exists,
        read: project::read_json,
        write: project::write_json,
        encode: project::encode_model,
        saved_model: project::saved_model,
    };
    App::new(AppInputs {
        window,
        project_file: project_file::ViewModel::new(storage, notifications.clone()),
        frame_section_form: frame_section::ViewModel::new(notifications.clone()),
        locker: model_locker::ViewModel::new(model_locker::ResultFiles::local(), notifications.clone()),
        run_form: run_modal::ViewModel::new(run_modal::launch),
        deformed_shape: deformed_shape::ViewModel::new(read_case),
        frame_diagram: frame_diagram::ViewModel::new(read_case),
        shell_diagram: shell_diagram::ViewModel::new(read_case),
        notifications,
    })
}
