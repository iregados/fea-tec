use iced::Task;

use crate::app::{App, Signal};
use crate::features::{model_locker, project_file};

impl App {
    /// Start unlocking or report the result of a lock change.
    pub(super) fn dispatch_model_locker(&mut self, message: model_locker::Message) -> Task<Signal> {
        match message {
            model_locker::Message::Unlock => self.unlock_model().map(Signal::Locker),
            model_locker::Message::Restored(res) => {
                if let Err(err) = self.locker.finish_restore(res) {
                    self.notifications.error(err);
                }
                Task::none()
            }
            model_locker::Message::Unlocked(res) => {
                if let Err(err) = self.locker.finish_unlock(res) {
                    self.notifications.error(err);
                }
                Task::none()
            }
        }
    }

    /// Apply opened projects and report file operation results.
    pub(super) fn dispatch_project_file(&mut self, message: project_file::Message) -> Task<Signal> {
        match message {
            project_file::Message::Opened(result) => match self.project_file.finish_open(result) {
                Ok(Some((path, snapshot, fingerprint))) => {
                    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("model.json");
                    let notice = format!("Opened {name}");
                    let restore = self.apply_loaded_project(path, snapshot, fingerprint);
                    self.notifications.notify(notice);
                    restore.map(Signal::Locker)
                }
                Ok(None) => Task::none(),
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
