use iced::Task;

use crate::app::{App, Signal};
use crate::features::run_modal;

impl App {
    /// Coordinate analysis execution, progress and model locking.
    pub(super) fn dispatch_run_modal(&mut self, message: run_modal::Message) -> Task<Signal> {
        match message {
            run_modal::Message::Toggle(id, on) => {
                self.run_form.toggle(id, on);
                Task::none()
            }
            run_modal::Message::Run => {
                self.clear_results();
                self.run_report.reset();
                let snapshot = self.snapshot_project();
                let files = self.project_file.clone();
                let locked = self.locker.locked();
                self.run_form
                    .run(snapshot, move |model| files.prepare_run(model, locked))
                    .map(Signal::RunModal)
            }
            run_modal::Message::Close => {
                self.run_form.close();
                Task::none()
            }
            run_modal::Message::Stage(stage) => {
                self.run_report.advance(stage);
                Task::none()
            }
            run_modal::Message::Finished { start, result } => {
                self.run_report.finish();
                if let Some(path) = self.run_form.finish(start, result)
                    && let Err(err) = self.locker.lock(path)
                {
                    self.notifications.error(err);
                }
                Task::none()
            }
        }
    }
}
