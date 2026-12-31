use std::path::PathBuf;

use iced::Task;

use super::super::{ResultFiles, domain::{Output, State}};
use crate::models::ProjectSnapshot;

#[derive(Clone)]
pub(crate) enum Message {
    Unlock,
    Restored(Result<Option<Output>, String>),
    Unlocked(Result<(), (Output, String)>),
}

pub(crate) struct ViewModel {
    files: ResultFiles,
    state: State,
}

impl ViewModel {
    pub(crate) fn new(files: ResultFiles) -> Self {
        Self { files, state: Default::default() }
    }

    pub(crate) fn locked(&self) -> bool {
        !matches!(self.state, State::Unlocked)
    }

    pub(crate) fn busy(&self) -> bool {
        matches!(self.state, State::Checking | State::Removing)
    }

    pub(crate) fn allow_edit(&self) -> Result<(), &'static str> {
        if self.locked() {
            return Err("Unlock the model before editing.");
        }
        Ok(())
    }

    pub(crate) fn lock(&mut self, output: PathBuf) -> Result<(), String> {
        match (self.files.identify)(output) {
            Ok(file) => {
                self.state = State::Locked(file);
                Ok(())
            }
            Err(error) => Err(format!("Could not lock analysis results. {error}")),
        }
    }

    pub(crate) fn restore(
        &mut self,
        path: PathBuf,
        fingerprint: u64,
        model: &ProjectSnapshot,
    ) -> Task<Message> {
        let nodes = model.nodes.len();
        let corners = crate::core::domain::geometry::shell::corner_count(&model.shells);
        let cases: Vec<_> = model.loads.ids().collect();
        self.state = State::Checking;
        let current = self.files.current;
        Task::perform(
            async move {
                std::panic::catch_unwind(|| current(&path, fingerprint, nodes, corners, cases))
                    .map_err(|_| "Could not read analysis results.".to_owned())
            },
            Message::Restored,
        )
    }

    pub(crate) fn unlock(&mut self) -> Task<Message> {
        let State::Locked(file) = &self.state else {
            return Task::none();
        };
        let output = file.clone();
        self.state = State::Removing;
        let remove = self.files.remove;
        Task::perform(
            async move {
                match remove(&output) {
                    Ok(()) => Ok(()),
                    Err(error) => Err((output, error)),
                }
            },
            Message::Unlocked,
        )
    }

    pub(crate) fn finish_restore(&mut self, result: Result<Option<Output>, String>) -> Result<(), String> {
        match result {
            Ok(file) => {
                self.state = file.map_or(State::Unlocked, State::Locked);
                Ok(())
            }
            Err(error) => {
                self.state = State::Unlocked;
                Err(error)
            }
        }
    }

    pub(crate) fn finish_unlock(&mut self, result: Result<(), (Output, String)>) -> Result<(), String> {
        match result {
            Ok(()) => {
                self.state = State::Unlocked;
                Ok(())
            }
            Err((file, error)) => {
                self.state = State::Locked(file);
                Err(error)
            }
        }
    }
}
