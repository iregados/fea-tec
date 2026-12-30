use std::path::PathBuf;

use futures_signals::signal::Signal;

use super::super::domain::build_view;
use crate::core::result_session::{Output, ReadCase, ResultSession, State};
use crate::models::{
    ProjectSnapshot,
    load::{LoadCase, LoadCaseId},
    shell_force::{ShellForceComponent, ShellForceView},
};

pub(crate) struct ViewModel(ResultSession<ShellForceComponent>);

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
        active: Option<&Output<ShellForceView>>,
        preferred_case: Option<LoadCaseId>,
    ) {
        let component = active.map_or(ShellForceComponent::default(), |o| o.view.component);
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

    pub(super) fn state(&self) -> impl std::ops::Deref<Target = State<ShellForceComponent>> + '_ {
        self.0.state()
    }

    pub(super) fn select_case(&self, id: LoadCaseId) {
        self.0.select_case(id);
    }

    pub(super) fn select_component(&self, component: ShellForceComponent) {
        self.0.set_option(component);
    }

    pub(super) fn show(
        &self,
        snapshot: impl FnOnce() -> Option<(PathBuf, ProjectSnapshot)>,
        on_show: impl FnOnce(Output<ShellForceView>) + Send + 'static,
    ) {
        self.0.show(
            snapshot,
            build_view,
            on_show,
        );
    }
}
