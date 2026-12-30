use futures_signals::signal::{Mutable, Signal};

use super::super::domain::Report;
use crate::eng::RunStage;

#[derive(Clone, Default)]
pub(crate) struct ViewModel {
    report: Mutable<Report>,
}

impl ViewModel {
    pub(crate) fn changes(&self) -> impl Signal<Item = ()> + use<> {
        self.report.signal_ref(|_| ())
    }

    pub(crate) fn begin(&self) -> impl FnMut(RunStage) + Send + use<> {
        self.report.lock_mut().reset();
        let report = self.report.clone();
        move |stage| report.lock_mut().advance(stage)
    }

    pub(crate) fn finish(&self) {
        self.report.lock_mut().finish();
    }

    pub(super) fn current(&self) -> Report {
        self.report.get()
    }
}
