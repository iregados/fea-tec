use std::path::PathBuf;

use iced::Task;

use crate::app::state::{LoadCaseId, LoadsState, Output, ProjectSnapshot, ShellForceComponent, ShellForceView};
use crate::core::domain::output::forces::shell_force::{build_view, component_name, unit};
use crate::features::output::result_session::{ReadCase, ResultSession, State};

#[derive(Clone, Copy)]
pub(crate) enum Message {
    SelectCase(LoadCaseId),
    SelectComponent(ShellForceComponent),
    Show,
    Close,
    SwitchToFrame,
}

pub(crate) struct ViewModel(ResultSession<ShellForceComponent>);

impl ViewModel {
    /// Creates a new shell diagram view model.
    pub(crate) fn new(read_case: ReadCase) -> Self {
        Self(ResultSession::new(read_case))
    }

    /// Returns whether the shell diagram dialog is currently open.
    pub(crate) fn is_open(&self) -> bool {
        self.0.is_open()
    }

    /// Opens the shell diagram dialog with optional active overlay and preferred case.
    pub(crate) fn open(
        &mut self,
        cases: &LoadsState,
        active: Option<&Output<ShellForceView>>,
        preferred_case: Option<LoadCaseId>,
    ) {
        let component = active.map_or(ShellForceComponent::default(), |o| o.view.component);
        self.0.open(cases, preferred_case.or_else(|| active.map(|o| o.case)), component);
    }

    /// Closes the shell diagram dialog.
    pub(crate) fn close(&mut self) {
        self.0.close();
    }

    /// Cancels any pending shell diagram load.
    pub(crate) fn cancel_pending(&mut self) {
        self.0.cancel_pending();
    }

    /// Returns the currently selected load case, if any.
    pub(crate) fn selected_case(&self) -> Option<LoadCaseId> {
        self.0.state().session.as_ref().and_then(|s| s.selected)
    }

    /// Returns the current session state for rendering.
    pub(super) fn state(&self) -> &State<ShellForceComponent> {
        self.0.state()
    }

    /// Formats the display name and unit for a shell force component.
    pub(super) fn component_summary(&self, component: ShellForceComponent) -> String {
        format!("{} ({})", component_name(component), unit(component))
    }

    /// Selects a load case for shell diagram display.
    pub(crate) fn select_case(&mut self, id: LoadCaseId) {
        self.0.select_case(id);
    }

    /// Selects a shell force component to display.
    pub(crate) fn select_component(&mut self, component: ShellForceComponent) {
        self.0.select_option(component);
    }

    /// Starts loading the shell diagram for the selected case and component.
    pub(crate) fn start_load(
        &mut self,
        snapshot: Option<(PathBuf, ProjectSnapshot)>,
    ) -> Task<(u64, Result<Output<ShellForceView>, String>)> {
        self.0.start_load(snapshot, build_view)
    }

    /// Completes an asynchronous shell diagram load.
    pub(crate) fn complete_load(
        &mut self,
        request_id: u64,
        result: Result<Output<ShellForceView>, String>,
    ) -> Option<Output<ShellForceView>> {
        self.0.complete_load(request_id, result)
    }
}
