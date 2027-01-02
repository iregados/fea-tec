use std::path::PathBuf;

use iced::Task;

use crate::app::state::{FrameForceComponent, FrameForceView, LoadCaseId, LoadsState, Output, ProjectSnapshot};
use crate::core::domain::output::forces::frame_force::{build_view, component_name, unit};
use crate::core::theme::sizes::DIAGRAM_RATIO;
use crate::features::output::result_session::{ReadCase, ResultSession, State};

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
    /// Creates a new frame diagram view model.
    pub(crate) fn new(read_case: ReadCase) -> Self {
        Self(ResultSession::new(read_case))
    }

    /// Returns whether the frame diagram dialog is currently open.
    pub(crate) fn is_open(&self) -> bool {
        self.0.is_open()
    }

    /// Opens the frame diagram dialog with optional active overlay and preferred case.
    pub(crate) fn open(
        &mut self,
        cases: &LoadsState,
        active: Option<&Output<FrameForceView>>,
        preferred_case: Option<LoadCaseId>,
    ) {
        let component = active.map_or(FrameForceComponent::default(), |o| o.view.component);
        self.0.open(cases, preferred_case.or_else(|| active.map(|o| o.case)), component);
    }

    /// Closes the frame diagram dialog.
    pub(crate) fn close(&mut self) {
        self.0.close();
    }

    /// Cancels any pending frame diagram load.
    pub(crate) fn cancel_pending(&mut self) {
        self.0.cancel_pending();
    }

    /// Returns the currently selected load case, if any.
    pub(crate) fn selected_case(&self) -> Option<LoadCaseId> {
        self.0.state().session.as_ref().and_then(|s| s.selected)
    }

    /// Returns the current session state for rendering.
    pub(super) fn state(&self) -> &State<FrameForceComponent> {
        self.0.state()
    }

    /// Formats the display name and unit for a frame force component.
    pub(super) fn component_summary(&self, component: FrameForceComponent) -> String {
        format!("{} ({})", component_name(component), unit(component))
    }

    /// Selects a load case for frame diagram display.
    pub(crate) fn select_case(&mut self, id: LoadCaseId) {
        self.0.select_case(id);
    }

    /// Selects a frame force component to display.
    pub(crate) fn select_component(&mut self, component: FrameForceComponent) {
        self.0.select_option(component);
    }

    /// Starts loading the frame diagram for the selected case and component.
    pub(crate) fn start_load(
        &mut self,
        snapshot: Option<(PathBuf, ProjectSnapshot)>,
    ) -> Task<(u64, Result<Output<FrameForceView>, String>)> {
        self.0.start_load(snapshot, |result, component| {
            build_view(result, component, DIAGRAM_RATIO)
        })
    }

    /// Completes an asynchronous frame diagram load.
    pub(crate) fn complete_load(
        &mut self,
        request_id: u64,
        result: Result<Output<FrameForceView>, String>,
    ) -> Option<Output<FrameForceView>> {
        self.0.complete_load(request_id, result)
    }
}
