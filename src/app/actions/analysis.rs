use std::time::Instant;

use iced::Task;
use iced::futures::channel::mpsc;

use crate::app::App;
use crate::core::domain::model_lock::ResultFile;
use crate::edit::model_ops::validate_analysis_assignments;
use crate::eng::RunStage;

#[derive(Clone)]
pub(crate) enum AnalysisEvent {
    SaveStarted(Instant),
    ModelReady(Instant),
    Progress(RunStage),
    Finished(Result<Option<ResultFile>, String>),
}

impl App {
    /// Prepare the selected analysis and stream worker events without blocking Iced.
    pub(in crate::app) fn start_analysis(&mut self) -> Task<AnalysisEvent> {
        if self.files_busy() {
            return Task::none();
        }
        let Some(selected) = self.run_form.begin_run() else { return Task::none() };
        self.clear_results();
        self.run_report.reset();
        let snapshot = self.snapshot_project();
        let files = self.project_file.clone();
        let locked = self.locked_result.is_some();
        let launch = self.launch_solver;
        let identify = self.result_files.identify;
        // The solver throttles progress. Queue completion behind it even during bursts.
        let (events, stream) = mpsc::unbounded();
        let worker = std::thread::Builder::new().spawn(move || {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                validate_analysis_assignments(&snapshot)?;
                let Some((path, expected)) = files.prepare_run(&snapshot, locked, || {
                    let _ = events.unbounded_send(AnalysisEvent::SaveStarted(Instant::now()));
                })? else {
                    return Ok(None);
                };
                let _ = events.unbounded_send(AnalysisEvent::ModelReady(Instant::now()));
                drop(snapshot);
                let output = launch(&path, selected, expected, &mut |stage| {
                    let _ = events.unbounded_send(AnalysisEvent::Progress(stage));
                })?;
                identify(output)
                    .map(Some)
                    .map_err(|error| format!("Could not lock analysis results. {error}"))
            }))
            .unwrap_or_else(|_| Err("Analysis stopped unexpectedly.".into()));
            let _ = events.unbounded_send(AnalysisEvent::Finished(result));
        });
        match worker {
            Ok(_) => Task::stream(stream),
            Err(error) => Task::done(AnalysisEvent::Finished(Err(format!(
                "Could not start analysis. {error}"
            )))),
        }
    }
}
