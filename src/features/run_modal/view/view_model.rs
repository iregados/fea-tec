use std::collections::BTreeSet;
use std::path::PathBuf;
use std::time::Instant;

use iced::Task;

use super::super::Launch;
use crate::core::domain::analysis::validade;
use crate::eng::RunStage;
use crate::models::{ProjectSnapshot, load::{LoadCase, LoadCaseId}, utils::EntityStore};

#[derive(Clone)]
pub(crate) enum Message {
    Toggle(LoadCaseId, bool),
    Run,
    Close,
    Stage(RunStage),
    Finished {
        start: Instant,
        result: Result<Option<PathBuf>, String>,
    },
}

pub(crate) struct ViewModel {
    launch: Launch,
    session: Option<Session>,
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

impl ViewModel {
    pub(crate) fn new(launch: Launch) -> Self {
        Self { launch, session: Default::default() }
    }

    pub(crate) fn is_open(&self) -> bool {
        self.session.is_some()
    }

    pub(crate) fn open(&mut self, cases: &EntityStore<LoadCaseId, LoadCase>) {
        if self.started().is_some() {
            return;
        }
        self.session = Some(Session {
            selected: cases.ids().collect(),
            status: Status::Ready,
        });
    }

    pub(crate) fn close(&mut self) {
        if !matches!(self.session.as_ref().map(|s| &s.status), Some(Status::Running(_))) {
            self.session = None;
        }
    }

    pub(crate) fn started(&self) -> Option<Instant> {
        match self.session.as_ref()?.status {
            Status::Running(start) => Some(start),
            _ => None,
        }
    }

    pub(crate) fn completion(
        &self,
        cases: &EntityStore<LoadCaseId, LoadCase>,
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

    pub(super) fn session(&self) -> Option<&Session> {
        self.session.as_ref()
    }

    pub(crate) fn toggle(&mut self, id: LoadCaseId, enabled: bool) {
        let Some(session) = self.session.as_mut() else { return };
        if !matches!(session.status, Status::Ready) {
            return;
        }
        if enabled {
            session.selected.insert(id);
        } else {
            session.selected.remove(&id);
        }
    }

    pub(crate) fn run(
        &mut self,
        model: ProjectSnapshot,
        prepare: impl FnOnce(&ProjectSnapshot) -> Result<Option<(PathBuf, Vec<u8>)>, String>
            + Send + 'static,
    ) -> Task<Message> {
        let Some(session) = self.session.as_mut() else { return Task::none() };
        if session.selected.is_empty() || !matches!(session.status, Status::Ready) {
            return Task::none();
        }
        let selected = session.selected.clone();
        let start = Instant::now();
        session.status = Status::Running(start);
        let launch = self.launch;
        Task::stream(iced::stream::channel(32, move |mut output: iced::futures::channel::mpsc::Sender<Message>| async move {
            let (tx, rx) = std::sync::mpsc::channel();
            let worker = std::thread::Builder::new().spawn(move || {
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    validade::assignments(&model)?;
                    let Some((path, expected)) = prepare(&model)? else {
                        return Ok(None);
                    };
                    drop(model);
                    launch(&path, selected, expected, &mut |stage| {
                        let _ = tx.send(Message::Stage(stage));
                    })
                    .map(Some)
                }))
                .unwrap_or_else(|_| Err("Analysis stopped unexpectedly.".into()));
                let _ = tx.send(Message::Finished { start, result });
            });
            if let Err(error) = worker {
                let _ = output.try_send(Message::Finished {
                    start,
                    result: Err(format!("Could not start analysis. {error}")),
                });
                return;
            }
            for msg in rx {
                let _ = output.try_send(msg);
            }
        }))
    }

    pub(crate) fn finish(&mut self, start: Instant, result: Result<Option<PathBuf>, String>) -> Option<PathBuf> {
        let mut locked_path = None;
        let status = match result {
            Ok(None) => Status::Ready,
            Ok(Some(path)) => {
                locked_path = Some(path);
                Status::Finished { start, end: Instant::now(), error: None }
            }
            Err(message) => Status::Finished { start, end: Instant::now(), error: Some(message) },
        };
        if let Some(session) = self.session.as_mut() {
            session.status = status;
        }
        locked_path
    }
}
