use iced::Task;

use crate::app::{App, Signal};
use crate::features::{project_file};

impl App {
    /// Report file errors after releasing the pending operation.
    pub(super) fn dispatch_result_file(
        &mut self,
        result: Result<Option<crate::core::domain::model_lock::ResultFile>, String>,
    ) {
        if let Err(error) = self.finish_result_file(result) {
            self.notifications.error(error);
        }
    }

    /// Apply opened projects and report file operation results.
    pub(super) fn dispatch_project_file(&mut self, message: project_file::Message) -> Task<Signal> {
        match message {
            project_file::Message::OpenPicked(path) => {
                self.project_file.load_picked(path).map(Signal::ProjectFile)
            }
            project_file::Message::Opened(result) => match self.project_file.finish_open(result) {
                Ok((path, snapshot, fingerprint)) => {
                    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("model.json");
                    let notice = format!("Opened {name}");
                    let restore = self.apply_loaded_project(path, snapshot, fingerprint);
                    self.notifications.notify(notice);
                    restore.map(Signal::ResultFileChecked)
                }
                Err(err) => {
                    self.notifications.error(err);
                    Task::none()
                }
            },
            project_file::Message::Saved(result) => {
                match self.project_file.finish_save(result) {
                    Ok(Some(path)) => {
                        self.notifications.notify(format!("Saved {}", path.display()));
                    }
                    Ok(None) => {}
                    Err(err) => self.notifications.error(err),
                }
                Task::none()
            }
        }
    }
}
