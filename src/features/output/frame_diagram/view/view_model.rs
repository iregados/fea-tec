use std::path::PathBuf;

use futures_signals::signal::Signal;

use super::super::domain::build_view;
use crate::core::result_session::{Output, ReadCase, ResultSession, State};
use crate::models::{
    ProjectSnapshot,
    frame_force::{FrameForceComponent, FrameForceView},
    load::{LoadCase, LoadCaseId},
};

pub(crate) struct ViewModel(ResultSession<FrameForceComponent>);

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

    pub(crate) fn open(
        &self,
        cases: &[LoadCase],
        active: Option<&Output<FrameForceView>>,
        preferred_case: Option<LoadCaseId>,
    ) {
        let component = active.map_or(FrameForceComponent::default(), |o| o.view.component);
        self.0.open(cases, preferred_case.or_else(|| active.map(|o| o.case)), component);
    }

    pub(crate) fn close(&self) {
        self.0.close();
    }

    pub(crate) fn clear(&self) {
        self.0.clear();
    }

    pub(crate) fn selected_case(&self) -> Option<LoadCaseId> {
        self.0.state().session.as_ref().and_then(|s| s.selected)
    }

    pub(super) fn state(&self) -> impl std::ops::Deref<Target = State<FrameForceComponent>> + '_ {
        self.0.state()
    }

    pub(super) fn select_case(&self, id: LoadCaseId) {
        self.0.select_case(id);
    }

    pub(super) fn select_component(&self, component: FrameForceComponent) {
        self.0.set_option(component);
    }

    pub(super) fn show(
        &self,
        snapshot: impl FnOnce() -> Option<(PathBuf, ProjectSnapshot)>,
        on_show: impl FnOnce(Output<FrameForceView>) + Send + 'static,
    ) {
        self.0.show(
            snapshot,
            |result, component| {
                build_view(result, component, crate::core::theme::sizes::DIAGRAM_RATIO)
            },
            on_show,
        );
    }
}
