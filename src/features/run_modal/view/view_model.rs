use std::collections::BTreeSet;
use std::path::PathBuf;
use std::time::Instant;

use futures_signals::signal::{Mutable, Signal};

use super::super::Launch;
use crate::eng::RunStage;
use crate::models::{ProjectSnapshot, load::{LoadCase, LoadCaseId}};

pub(crate) struct ViewModel {
    launch: Launch,
    session: Mutable<Option<Session>>,
}

pub(super) struct Session {
    pub(super) selected: BTreeSet<LoadCaseId>,
    pub(super) status: Status,
}

pub(super) enum Status {
    Ready,
    Running(Instant),
    Finished {
        start: Instant,
        end: Instant,
        error: Option<String>,
    },
}

pub(crate) struct Completion {
    pub(crate) start: Instant,
    pub(crate) end: Instant,
    pub(crate) error: Option<String>,
    pub(crate) cases: Vec<String>,
}

impl ViewModel {
    pub(crate) fn new(launch: Launch) -> Self {
        Self { launch, session: Default::default() }
    }

    pub(crate) fn changes(&self) -> impl Signal<Item = ()> + use<> {
        self.session.signal_ref(|_| ())
    }

    pub(crate) fn is_open(&self) -> bool {
        self.session.lock_ref().is_some()
    }

    pub(crate) fn open(&self, cases: &[LoadCase]) {
        if self.started().is_some() {
            return;
        }
        self.session.set(Some(Session {
            selected: cases.iter().map(|case| case.id).collect(),
            status: Status::Ready,
        }));
    }

    pub(crate) fn close(&self) {
        let mut state = self.session.lock_mut();
        if !matches!(state.as_ref().map(|s| &s.status), Some(Status::Running(_))) {
            *state = None;
        }
    }

    pub(crate) fn started(&self) -> Option<Instant> {
        match self.session.lock_ref().as_ref()?.status {
            Status::Running(start) => Some(start),
            _ => None,
        }
    }

    pub(crate) fn completion(&self, cases: &[LoadCase]) -> Option<Completion> {
        let state = self.session.lock_ref();
        let session = state.as_ref()?;
        let Status::Finished { start, end, error } = &session.status else { return None };
        Some(Completion {
            start: *start,
            end: *end,
            error: error.clone(),
            cases: cases.iter()
                .filter(|case| session.selected.contains(&case.id))
                .map(|case| case.name.clone())
                .collect(),
        })
    }

    pub(super) fn session(&self) -> impl std::ops::Deref<Target = Option<Session>> + '_ {
        self.session.lock_ref()
    }

    pub(super) fn toggle(&self, id: LoadCaseId, enabled: bool) {
        let mut state = self.session.lock_mut();
        let Some(session) = state.as_mut() else { return };
        if !matches!(session.status, Status::Ready) {
            return;
        }
        if enabled {
            session.selected.insert(id);
        } else {
            session.selected.remove(&id);
        }
    }

    pub(crate) fn run<F: FnMut(RunStage) + Send + 'static>(
        &self,
        snapshot: impl FnOnce() -> ProjectSnapshot,
        prepare: impl FnOnce(&ProjectSnapshot) -> Result<Option<(PathBuf, Vec<u8>)>, String>
            + Send + 'static,
        on_start: impl FnOnce() -> F,
        on_success: impl FnOnce(PathBuf) + Send + 'static,
    ) {
        let mut state = self.session.lock_mut();
        let Some(session) = state.as_mut() else { return };
        if session.selected.is_empty() || !matches!(session.status, Status::Ready) {
            return;
        }
        let selected = session.selected.clone();
        let start = Instant::now();
        session.status = Status::Running(start);
        drop(state);
        let model = snapshot();
        let mut report = on_start();
        let launch = self.launch;
        let target = self.session.clone();
        let worker = std::thread::Builder::new().spawn(move || {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                super::super::domain::validate_shell_assignments(&model)?;
                let Some((path, expected)) = prepare(&model)? else {
                    return Ok(None);
                };
                drop(model);
                launch(&path, selected, expected, &mut report).map(Some)
            })).unwrap_or_else(|_| Err("Analysis stopped unexpectedly.".into()));
            let status = match result {
                Ok(None) => Status::Ready,
                Ok(Some(path)) => {
                    on_success(path);
                    Status::Finished { start, end: Instant::now(), error: None }
                }
                Err(message) => Status::Finished { start, end: Instant::now(), error: Some(message) },
            };
            if let Some(session) = target.lock_mut().as_mut() {
                session.status = status;
            }
        });
        if let Err(error) = worker
            && let Some(session) = self.session.lock_mut().as_mut()
        {
            session.status = Status::Finished {
                start,
                end: Instant::now(),
                error: Some(format!("Could not start analysis. {error}")),
            };
        }
    }
}
