use iced::Task;

use crate::app::App;
use crate::features::run_modal;

impl App {
    /// Prepare the current project and start the selected analysis.
    pub(in crate::app) fn start_analysis(&mut self) -> Task<run_modal::Message> {
        self.clear_results();
        self.run_report.reset();
        let snapshot = self.snapshot_project();
        let files = self.project_file.clone();
        let locked = self.locker.locked();
        self.run_form
            .run(snapshot, move |model| files.prepare_run(model, locked))
    }
}
