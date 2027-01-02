use std::path::PathBuf;

use iced::Task;

use crate::app::App;
use crate::core::domain::geometry;
use crate::core::domain::model_lock::{self, ResultFile};
use crate::models::ProjectSnapshot;

impl App {
    /// Check the opened project for matching results before enabling edits.
    pub(super) fn restore_lock(
        &mut self,
        path: PathBuf,
        fingerprint: u64,
        model: &ProjectSnapshot,
    ) -> Task<Result<Option<ResultFile>, String>> {
        let nodes = model.nodes.len();
        let corners = geometry::shell::corner_count(&model.shells);
        let cases = model.loads.ids().collect();
        let current = self.result_files.current;
        model_lock::begin_restore(&mut self.locked_result, &mut self.result_pending);
        Task::perform(
            async move {
                std::panic::catch_unwind(|| current(&path, fingerprint, nodes, corners, cases))
                    .map_err(|_| "Could not read analysis results.".to_owned())
            },
            std::convert::identity,
        )
    }

    /// Keep the model locked until its verified result file is removed.
    pub(in crate::app) fn unlock_model(&mut self) -> Task<Result<Option<ResultFile>, String>> {
        if self.files_busy() {
            return Task::none();
        }
        let Some(file) = model_lock::begin_unlock(self.locked_result.as_ref(), &mut self.result_pending)
        else {
            return Task::none();
        };
        self.clear_results();
        let remove = self.result_files.remove;
        Task::perform(async move { remove(&file).map(|()| None) }, std::convert::identity)
    }

    /// Apply a completed result check, publication or removal.
    pub(in crate::app) fn finish_result_file(
        &mut self,
        outcome: Result<Option<ResultFile>, String>,
    ) -> Result<(), String> {
        model_lock::finish(&mut self.locked_result, &mut self.result_pending, outcome)
    }

    /// Check whether editing is allowed and report any lock error.
    pub(in crate::app) fn allow_edit(&mut self) -> bool {
        if let Err(err) = self.check_edit() {
            self.notifications.error(err);
            return false;
        }
        true
    }
}
