use std::path::PathBuf;

use futures_signals::signal::Signal;

use super::super::domain::build_view;
use crate::core::result_session::{Output, ReadCase, ResultSession, State};
use crate::models::{ProjectSnapshot, deformed::DeformedView, load::{LoadCase, LoadCaseId}};

pub(crate) struct ViewModel(ResultSession<()>);

impl ViewModel {
    pub(crate) fn new(read_case: ReadCase) -> Self {
        Self(ResultSession::new(read_case))
    }

    pub(crate) fn changes(&self) -> impl Signal<Item = ()> + use<> {
        self.0.changes()
    }

    pub(crate) fn is_open(&self) -> bool {
        self.0.is_open()
    }

    pub(crate) fn open(&self, cases: &[LoadCase], active: Option<&Output<DeformedView>>) {
        self.0.open(cases, active.map(|o| o.case), ());
    }

    pub(crate) fn close(&self) {
        self.0.close();
    }

    pub(crate) fn clear(&self) {
        self.0.clear();
    }

    pub(super) fn state(&self) -> impl std::ops::Deref<Target = State<()>> + '_ {
        self.0.state()
    }

    pub(super) fn select(&self, id: LoadCaseId) {
        self.0.select_case(id);
    }

    pub(super) fn show(
        &self,
        snapshot: impl FnOnce() -> Option<(PathBuf, ProjectSnapshot)>,
        on_show: impl FnOnce(Output<DeformedView>) + Send + 'static,
    ) {
        self.0.show(
            snapshot,
            |result, ()| {
                build_view(result, crate::core::theme::sizes::DEFORMATION_RATIO)
            },
            on_show,
        );
    }
}
