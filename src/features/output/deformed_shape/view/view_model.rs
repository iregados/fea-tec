use std::path::PathBuf;

use iced::Task;

use crate::app::state::{DeformedView, LoadCaseId, LoadsState, Output, ProjectSnapshot};
use crate::core::domain::output::deformed::build_view;
use crate::core::theme::sizes::DEFORMATION_RATIO;
use crate::features::output::result_session::{ReadCase, ResultSession, State};

#[derive(Clone, Copy)]
pub(crate) enum Message {
    SelectCase(LoadCaseId),
    Show,
    Close,
}

pub(crate) struct ViewModel(ResultSession<()>);

impl ViewModel {
    /// Creates a new deformed shape view model.
    pub(crate) fn new(read_case: ReadCase) -> Self {
        Self(ResultSession::new(read_case))
    }

    /// Returns whether the deformed shape dialog is currently open.
    pub(crate) fn is_open(&self) -> bool {
        self.0.is_open()
    }

    /// Opens the deformed shape dialog for the available load cases.
    pub(crate) fn open(&mut self, cases: &LoadsState, active: Option<&Output<DeformedView>>) {
        self.0.open(cases, active.map(|o| o.case), ());
    }

    /// Closes the deformed shape dialog.
    pub(crate) fn close(&mut self) {
        self.0.close();
    }

    /// Cancels any pending deformed shape load.
    pub(crate) fn cancel_pending(&mut self) {
        self.0.cancel_pending();
    }

    /// Returns the current session state for rendering.
    pub(super) fn state(&self) -> &State<()> {
        self.0.state()
    }

    /// Selects a load case for deformed shape display.
    pub(crate) fn select_case(&mut self, id: LoadCaseId) {
        self.0.select_case(id);
    }

    /// Starts loading the deformed shape for the selected load case.
    pub(crate) fn start_load(
        &mut self,
        snapshot: Option<(PathBuf, ProjectSnapshot)>,
    ) -> Task<(u64, Result<Output<DeformedView>, String>)> {
        self.0.start_load(snapshot, |result, ()| build_view(result, DEFORMATION_RATIO))
    }

    /// Completes an asynchronous deformed shape load.
    pub(crate) fn complete_load(
        &mut self,
        request_id: u64,
        result: Result<Output<DeformedView>, String>,
    ) -> Option<Output<DeformedView>> {
        self.0.complete_load(request_id, result)
    }
}
