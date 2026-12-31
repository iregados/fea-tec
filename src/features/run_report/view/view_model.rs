use super::super::domain::Report;
use crate::eng::RunStage;

#[derive(Default)]
pub(crate) struct ViewModel {
    report: Report,
}

impl ViewModel {
    pub(crate) fn reset(&mut self) {
        self.report.reset();
    }

    pub(crate) fn advance(&mut self, stage: RunStage) {
        self.report.advance(stage);
    }

    pub(crate) fn finish(&mut self) {
        self.report.finish();
    }

    pub(super) fn current(&self) -> Report {
        self.report
    }
}
