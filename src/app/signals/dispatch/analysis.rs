use iced::Task;

use crate::app::{App, Signal};
use crate::app::actions::AnalysisEvent;
use crate::features::run_modal;

impl App {
    /// Handle case selection, run requests and dismissal.
    pub(super) fn dispatch_run_modal(&mut self, message: run_modal::Message) -> Task<Signal> {
        match message {
            run_modal::Message::Toggle(id, on) => {
                self.run_form.toggle_case(id, on);
                Task::none()
            }
            run_modal::Message::Run => self.start_analysis().map(Signal::Analysis),
            run_modal::Message::Close => {
                self.run_form.close();
                Task::none()
            }
        }
    }

    /// Update progress and lock published results after a successful run.
    pub(super) fn dispatch_analysis(&mut self, event: AnalysisEvent) {
        match event {
            AnalysisEvent::SaveStarted(at) => self.run_report.pause_for_save(at),
            AnalysisEvent::ModelReady(at) => self.run_report.resume_after_save(at),
            AnalysisEvent::Progress(stage) => self.run_report.advance(stage),
            AnalysisEvent::Finished(result) => {
                match result {
                    Ok(None) => self.run_form.resume_selection(),
                    Err(error) => self.run_form.finish_run(Some(error)),
                    Ok(Some(file)) => {
                        self.run_report.record_success();
                        self.run_form.finish_run(None);
                        self.dispatch_result_file(Ok(Some(file)));
                    }
                }
            }
        }
    }
}
