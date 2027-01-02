use std::collections::BTreeSet;
use std::time::Instant;

use crate::app::state::{LoadCaseId, LoadsState};

#[derive(Clone)]
pub(crate) enum Message {
    Toggle(LoadCaseId, bool),
    Run,
    Close,
}

#[derive(Default)]
pub(crate) struct ViewModel {
    session: Option<Session>,
}

struct Session {
    selected: BTreeSet<LoadCaseId>,
    status: Status,
}

enum Status {
    Ready,
    Running(Instant),
    Finished {
        start: Instant,
        end: Instant,
        error: Option<String>,
    },
}

impl ViewModel {
    /// Check whether selection, progress or the final report is visible.
    pub(crate) fn is_open(&self) -> bool {
        self.session.is_some()
    }

    /// Start a selection with every available load case checked.
    pub(crate) fn open(&mut self, cases: &LoadsState) {
        if self.started().is_none() {
            self.session = Some(Session {
                selected: cases.ids().collect(),
                status: Status::Ready,
            });
        }
    }

    /// Dismiss the selection or report while keeping active runs visible.
    pub(crate) fn close(&mut self) {
        if self.started().is_none() {
            self.session = None;
        }
    }

    /// Return the start time while the analysis is running.
    pub(crate) fn started(&self) -> Option<Instant> {
        match self.session.as_ref()?.status {
            Status::Running(start) => Some(start),
            Status::Ready | Status::Finished { .. } => None,
        }
    }

    /// Supply frozen timings, selected case names and any failure to the report.
    pub(crate) fn completion(
        &self,
        cases: &LoadsState,
    ) -> Option<(Instant, Instant, Vec<String>, Option<String>)> {
        let session = self.session.as_ref()?;
        let Status::Finished { start, end, error } = &session.status else { return None };
        let names = cases
            .iter_sorted()
            .into_iter()
            .filter(|(id, _)| session.selected.contains(id))
            .map(|(_, case)| case.name.clone())
            .collect();
        Some((*start, *end, names, error.clone()))
    }

    /// Expose checked cases only while the selection is editable.
    pub(super) fn ready_selection(&self) -> Option<&BTreeSet<LoadCaseId>> {
        let session = self.session.as_ref()?;
        matches!(session.status, Status::Ready).then_some(&session.selected)
    }

    /// Update one checkbox before the analysis starts.
    pub(crate) fn toggle_case(&mut self, id: LoadCaseId, enabled: bool) {
        let Some(Session { selected, status: Status::Ready }) = &mut self.session else { return };
        if enabled {
            selected.insert(id);
        } else {
            selected.remove(&id);
        }
    }

    /// Freeze a nonempty selection and start the progress timer.
    pub(crate) fn begin_run(&mut self) -> Option<BTreeSet<LoadCaseId>> {
        let session = self.session.as_mut()?;
        if session.selected.is_empty() || !matches!(session.status, Status::Ready) {
            return None;
        }
        session.status = Status::Running(Instant::now());
        Some(session.selected.clone())
    }

    /// Restore the checked cases when the save dialog is cancelled.
    pub(crate) fn resume_selection(&mut self) {
        if let Some(session) = &mut self.session {
            session.status = Status::Ready;
        }
    }

    /// Freeze the report timing and any analysis error.
    pub(crate) fn finish_run(&mut self, error: Option<String>) {
        let Some(session) = self.session.as_mut() else { return };
        let Status::Running(start) = session.status else { return };
        session.status = Status::Finished { start, end: Instant::now(), error };
    }
}
