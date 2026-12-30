use std::path::PathBuf;

use futures_signals::signal::{Mutable, Signal};

use super::super::{ResultFiles, domain::State};
use crate::core::notification::Notifications;
use crate::models::ProjectSnapshot;

#[derive(Clone)]
pub(crate) struct ViewModel {
    notifications: Notifications,
    files: ResultFiles,
    state: Mutable<State>,
}

impl ViewModel {
    pub(crate) fn new(files: ResultFiles, notifications: Notifications) -> Self {
        Self { files, notifications, state: Default::default() }
    }

    pub(crate) fn changes(&self) -> impl Signal<Item = ()> + use<> {
        self.state.signal_ref(|_| ())
    }

    pub(crate) fn locked(&self) -> bool {
        !matches!(*self.state.lock_ref(), State::Unlocked)
    }

    pub(crate) fn busy(&self) -> bool {
        matches!(*self.state.lock_ref(), State::Checking | State::Removing)
    }

    pub(crate) fn allow_edit(&self) -> bool {
        if self.locked() {
            self.notifications.error("Unlock the model before editing.");
            return false;
        }
        true
    }

    pub(crate) fn lock(&self, output: PathBuf) {
        match (self.files.identify)(output) {
            Ok(file) => self.state.set(State::Locked(file)),
            Err(error) => self.notifications.error(format!("Could not lock analysis results. {error}")),
        }
    }

    pub(crate) fn restore(&self, path: PathBuf, fingerprint: u64, model: &ProjectSnapshot) {
        let nodes = model.nodes.len();
        let corners = model.shell_corner_count();
        let cases: Vec<_> = model.loads.cases.iter().map(|case| case.id).collect();
        self.state.set(State::Checking);
        let model = self.clone();
        let worker = std::thread::Builder::new().spawn(move || {
            let output = std::panic::catch_unwind(|| {
                (model.files.current)(&path, fingerprint, nodes, corners, cases)
            }).unwrap_or_else(|_| {
                model.notifications.error("Could not read analysis results.");
                None
            });
            model.state.set(output.map_or(State::Unlocked, State::Locked));
        });
        if let Err(error) = worker {
            self.state.set(State::Unlocked);
            self.notifications.error(format!("Could not check analysis results. {error}"));
        }
    }

    pub(super) fn unlock(&self, clear_output: impl FnOnce()) {
        let output = {
            let mut state = self.state.lock_mut();
            let State::Locked(file) = &*state else { return };
            let output = file.clone();
            *state = State::Removing;
            output
        };
        clear_output();
        let worker = self.clone();
        let worker_output = output.clone();
        if let Err(error) = std::thread::Builder::new().spawn(move || {
            match (worker.files.remove)(&worker_output) {
                Ok(()) => worker.state.set(State::Unlocked),
                Err(error) => {
                    worker.state.set(State::Locked(worker_output));
                    worker.notifications.error(error);
                }
            }
        }) {
            self.state.set(State::Locked(output));
            self.notifications.error(format!("Could not unlock model. {error}"));
        }
    }
}
