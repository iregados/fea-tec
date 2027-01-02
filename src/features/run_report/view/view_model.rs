use std::time::Instant;

use super::super::domain::Report;
use crate::eng::RunStage;

#[derive(Default)]
pub(crate) struct ViewModel {
    report: Report,
}

impl ViewModel {
    /// Pause the report while the user saves the model.
    pub(crate) fn pause_for_save(&mut self, at: Instant) {
        self.report.pause_for_save(at);
    }

    /// Resume the report once the saved model is ready.
    pub(crate) fn resume_after_save(&mut self, at: Instant) {
        self.report.resume_after_save(at);
    }

    /// Clear the previous run's displayed progress.
    pub(crate) fn reset(&mut self) {
        self.report.reset();
    }

    /// Apply a solver progress update.
    pub(crate) fn advance(&mut self, stage: RunStage) {
        self.report.advance(stage);
    }

    /// Keep successful timings for the next run.
    pub(crate) fn record_success(&mut self) {
        self.report.record_success();
    }

    /// Borrow the current report for rendering.
    pub(super) fn report(&self) -> &Report {
        &self.report
    }
}
