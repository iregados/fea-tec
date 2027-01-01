use std::path::PathBuf;

use iced::Task;

use crate::core::domain::output::forces::frame_force::build_view;
use crate::app::state::Output;
use crate::features::output::result_session::{ReadCase, ResultSession, State};
use crate::models::{
    ProjectSnapshot,
    output::forces::frame_force::{FrameForceComponent, FrameForceView},
    load::{LoadCase, LoadCaseId},
    utils::EntityStore,
};

#[derive(Clone, Copy)]
pub(crate) enum Message {
    SelectCase(LoadCaseId),
    SelectComponent(FrameForceComponent),
    Show,
    Close,
    SwitchToShell,
}

pub(crate) struct ViewModel(ResultSession<FrameForceComponent>);

impl ViewModel {
    pub(crate) fn new(read_case: ReadCase) -> Self {
        Self(ResultSession::new(read_case))
    }

    pub(crate) fn is_open(&self) -> bool {
        self.0.is_open()
    }

    pub(crate) fn open(
        &mut self,
        cases: &EntityStore<LoadCaseId, LoadCase>,
        active: Option<&Output<FrameForceView>>,
        preferred_case: Option<LoadCaseId>,
    ) {
        let component = active.map_or(FrameForceComponent::default(), |o| o.view.component);
        self.0.open(cases, preferred_case.or_else(|| active.map(|o| o.case)), component);
    }

    pub(crate) fn close(&mut self) {
        self.0.close();
    }

    pub(crate) fn clear(&mut self) {
        self.0.clear();
    }

    pub(crate) fn selected_case(&self) -> Option<LoadCaseId> {
        self.0.state().session.as_ref().and_then(|s| s.selected)
    }

    pub(super) fn state(&self) -> &State<FrameForceComponent> {
        self.0.state()
    }

    pub(crate) fn select_case(&mut self, id: LoadCaseId) {
        self.0.select_case(id);
    }

    pub(crate) fn select_component(&mut self, component: FrameForceComponent) {
        self.0.set_option(component);
    }

    pub(crate) fn show(
        &mut self,
        snapshot: impl FnOnce() -> Option<(PathBuf, ProjectSnapshot)>,
    ) -> Task<(u64, Result<Output<FrameForceView>, String>)> {
        self.0.show(
            snapshot,
            |result, component| {
                build_view(result, component, crate::core::theme::sizes::DIAGRAM_RATIO)
            },
        )
    }

    pub(crate) fn finish(
        &mut self,
        request_id: u64,
        result: Result<Output<FrameForceView>, String>,
    ) -> Option<Output<FrameForceView>> {
        self.0.finish(request_id, result)
    }
}
