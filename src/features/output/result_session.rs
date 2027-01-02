use std::path::{Path, PathBuf};
use std::sync::Arc;

use iced::Task;

use crate::app::state::{LoadCaseId, LoadsState, Output, ProjectSnapshot};
use crate::eng::fem_solver::api::SolvedCase;

pub(super) struct Session<Opt> {
    pub(super) selected: Option<LoadCaseId>,
    pub(super) option: Opt,
    pub(super) error: Option<String>,
    pub(super) loading: bool,
}

pub(super) struct State<Opt> {
    pub(super) session: Option<Session<Opt>>,
    active_request: Option<u64>,
    next_request: u64,
}

impl<Opt> Default for State<Opt> {
    /// Creates an empty session state with no active request.
    fn default() -> Self {
        Self {
            session: None,
            active_request: None,
            next_request: 0,
        }
    }
}

pub(crate) type ReadCase = for<'a> fn(
    &Path,
    &'a ProjectSnapshot,
    LoadCaseId,
) -> Result<SolvedCase<'a>, Box<dyn std::error::Error>>;

pub(super) struct ResultSession<Opt> {
    read_case: ReadCase,
    state: State<Opt>,
}

impl<Opt: Copy + PartialEq + Send + Sync + 'static> ResultSession<Opt> {
    /// Creates a new result session with the given case reader.
    pub(super) fn new(read_case: ReadCase) -> Self {
        Self { read_case, state: Default::default() }
    }

    /// Returns whether the output dialog session is currently open.
    pub(super) fn is_open(&self) -> bool {
        self.state.session.is_some()
    }

    /// Opens the session, preselecting the active or first available load case.
    pub(super) fn open(&mut self, cases: &LoadsState, active: Option<LoadCaseId>, option: Opt) {
        let active = active.filter(|id| cases.contains(*id));
        let selected = active.or_else(|| cases.iter_sorted().first().map(|(id, _)| *id));
        self.state.session = Some(Session {
            selected,
            option,
            error: None,
            loading: false,
        });
    }

    /// Closes the session and discards any active request.
    pub(super) fn close(&mut self) {
        self.state.session = None;
        self.state.active_request = None;
    }

    /// Cancels any pending load request without closing the session.
    pub(super) fn cancel_pending(&mut self) {
        self.state.active_request = None;
        if let Some(session) = self.state.session.as_mut() {
            session.loading = false;
        }
    }

    /// Returns a read-only reference to the current session state.
    pub(super) fn state(&self) -> &State<Opt> {
        &self.state
    }

    /// Selects a load case and clears any previous error when the selection changes.
    pub(super) fn select_case(&mut self, id: LoadCaseId) {
        let Some(session) = self.state.session.as_mut() else { return };
        if session.loading || session.selected == Some(id) {
            return;
        }
        session.selected = Some(id);
        session.error = None;
    }

    /// Selects an output option and clears any previous error when the option changes.
    pub(super) fn select_option(&mut self, option: Opt) {
        let Some(session) = self.state.session.as_mut() else { return };
        if session.loading || session.option == option {
            return;
        }
        session.option = option;
        session.error = None;
    }

    /// Starts an asynchronous load of the selected case using the given snapshot and builder.
    pub(super) fn start_load<V: Send + Sync + 'static>(
        &mut self,
        snapshot: Option<(PathBuf, ProjectSnapshot)>,
        build: impl FnOnce(SolvedCase<'_>, Opt) -> Result<V, String> + Send + 'static,
    ) -> Task<(u64, Result<Output<V>, String>)> {
        let Some(session) = self.state.session.as_mut() else { return Task::none() };
        if session.loading {
            return Task::none();
        }
        let Some(case) = session.selected else { return Task::none() };
        let option = session.option;
        let Some((path, model)) = snapshot else {
            session.error = Some("Save the model and run analysis before viewing output.".into());
            return Task::none();
        };
        self.state.next_request = self.state.next_request.wrapping_add(1);
        let request_id = self.state.next_request;
        self.state.active_request = Some(request_id);
        session.loading = true;
        session.error = None;
        let read_case = self.read_case;
        Task::perform(
            async move {
                let result = read_case(&path, &model, case)
                    .map_err(|e| e.to_string())
                    .and_then(|result| build(result, option));
                result.map(|view| Output { case, view: Arc::new(view) })
            },
            move |result| (request_id, result),
        )
    }

    /// Completes an asynchronous load, closing the session on success or recording the error.
    pub(super) fn complete_load<V>(&mut self, request_id: u64, result: Result<Output<V>, String>) -> Option<Output<V>> {
        if self.state.active_request != Some(request_id) {
            return None;
        }
        self.state.active_request = None;
        match result {
            Ok(output) => {
                self.state.session = None;
                Some(output)
            }
            Err(error) => {
                if let Some(session) = self.state.session.as_mut() {
                    session.loading = false;
                    session.error = Some(error);
                }
                None
            }
        }
    }
}
