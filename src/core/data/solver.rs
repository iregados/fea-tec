use std::collections::BTreeSet;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use hdf5_writer::{DatasetBuilder, Hdf5Builder, Hdf5Writer, WriteOptions};

use crate::core::domain::analysis::{peak, solve};
use crate::core::data::{model_fingerprint, output_path};
use crate::core::data::project::read_verified_json;
use crate::eng::RunStage;
use crate::eng::fem_solver::api::CaseResult;
use crate::models::load::LoadCaseId;

#[derive(serde::Serialize, serde::Deserialize)]
enum Response {
    Progress(RunStage),
    Summary(Vec<(u64, f64, f64)>),
}

/// Forward progress and require one final summary covering the selected cases.
fn read_solver_responses(
    output: impl Read,
    mut selected: BTreeSet<LoadCaseId>,
    mut report: impl FnMut(RunStage),
) -> Result<(), String> {
    let mut finished = false;
    for line in BufReader::new(output).lines() {
        let line = line.map_err(|e| format!("Could not read solver response. {e}"))?;
        if finished {
            return Err("Unexpected data after solver summary.".into());
        }
        match serde_json::from_str(&line).map_err(|e| format!("Invalid solver response. {e}"))? {
            Response::Progress(stage) => report(stage),
            Response::Summary(rows) => {
                if rows.len() != selected.len()
                    || rows.iter().any(|&(id, _, _)| !selected.remove(&LoadCaseId(id)))
                {
                    return Err("Solver summary does not match the selected load cases.".into());
                }
                finished = true;
            }
        }
    }
    finished.then_some(()).ok_or_else(|| "Missing solver summary.".into())
}

pub(crate) type LaunchSolver = fn(
    &Path,
    BTreeSet<LoadCaseId>,
    Vec<u8>,
    &mut (dyn FnMut(RunStage) + Send),
) -> Result<PathBuf, String>;

/// Run the solver child and return its result path after successful publication.
pub(crate) fn launch_solver(
    path: &Path,
    selected: BTreeSet<LoadCaseId>,
    expected: Vec<u8>,
    report: &mut (dyn FnMut(RunStage) + Send),
) -> Result<PathBuf, String> {
    let mut command = Command::new(std::env::current_exe().map_err(|e| e.to_string())?);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }
    let ids: Vec<_> = selected.iter().map(|id| id.0).collect();
    let header = serde_json::to_string(&ids).map_err(|e| e.to_string())?;
    let mut child = command.arg("--solve").arg(path)
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped())
        .spawn().map_err(|e| format!("Could not start solver. {e}"))?;
    let mut input = child.stdin.take().ok_or("Missing solver input pipe.")?;
    let sent = writeln!(input, "{header}").and_then(|_| input.write_all(&expected));
    drop(input);
    drop(expected);
    let stdout = child.stdout.take().ok_or("Missing solver output pipe.")?;
    // Drain stderr concurrently so diagnostics cannot block the progress stream.
    let (output, response) = std::thread::scope(|scope| {
        let reader = scope.spawn(move || read_solver_responses(stdout, selected, report));
        (child.wait_with_output(), reader.join())
    });
    let output = output.map_err(|e| format!("Solver stopped. {e}"))?;
    if !output.status.success() {
        let message = String::from_utf8_lossy(&output.stderr);
        return Err(if message.trim().is_empty() {
            format!("Solver stopped unexpectedly ({})", output.status)
        } else {
            message.trim().to_owned()
        });
    }
    sent.map_err(|e| format!("Could not send model. {e}"))?;
    response.map_err(|_| "Solver response reader stopped unexpectedly.")??;
    Ok(output_path(path))
}

/// Flush one solver response to the parent process.
fn send_response(response: Response) -> std::io::Result<()> {
    let mut output = std::io::stdout().lock();
    serde_json::to_writer(&mut output, &response)?;
    writeln!(output)?;
    output.flush()
}

/// Limit progress traffic during assembly and recovery.
fn report_progress(stage: RunStage) {
    // Bound pipe traffic to at most 100 updates per counted stage.
    if let RunStage::Assembling { completed, total } | RunStage::Recovering { completed, total } = stage
        && !completed.is_multiple_of(total.div_ceil(100).max(1))
    {
        return;
    }
    // A lost progress listener must not interrupt calculations. The summary is mandatory.
    let _ = send_response(Response::Progress(stage));
}

/// Verify the saved snapshot, solve selected cases and publish the result file.
pub(crate) fn run_solver_worker() -> Result<(), String> {
    let path = PathBuf::from(std::env::args_os().nth(2).ok_or("Missing model path.")?);
    let mut input = std::io::stdin().lock();
    let mut header = String::new();
    input.read_line(&mut header).map_err(|e| e.to_string())?;
    let selected: BTreeSet<u64> = serde_json::from_str(&header).map_err(|e| e.to_string())?;
    let mut expected = Vec::new();
    input.read_to_end(&mut expected).map_err(|e| e.to_string())?;
    report_progress(RunStage::Verifying);
    let model = read_verified_json(&path, &expected)?;
    let fingerprint = model_fingerprint(&expected);
    drop(expected);
    let selected = selected.into_iter().map(LoadCaseId).collect();
    let results = solve(&model, &selected, &mut report_progress)?;
    report_progress(RunStage::Writing);
    let ids: Vec<_> = results.iter().map(|case| case.id.0).collect();
    let target = output_path(&path);
    let corners = crate::core::domain::geometry::shell::corner_count(&model.shells);
    write_results(&target, fingerprint, &ids, model.nodes.len(), corners, &results)
        .map_err(|e| format!("Could not save {}. {e}", target.display()))?;
    report_progress(RunStage::Finalizing);
    let summary = ids.iter().zip(&results).map(|(id, result)| {
        let p = peak(result);
        (*id, p.translation, p.reaction)
    }).collect();
    send_response(Response::Summary(summary)).map_err(|e| e.to_string())
}

/// Write HDF5 datasets to a temporary file and atomically publish them.
fn write_results(
    target: &Path,
    fingerprint: u64,
    ids: &[u64],
    nodes: usize,
    corners: usize,
    results: &[CaseResult],
) -> Result<(), Box<dyn std::error::Error>> {
    let cases = ids.len() as u64;
    let mut file = Hdf5Builder::new()
        .dataset(DatasetBuilder::typed_data("model_fingerprint", vec![1], &[fingerprint])?)
        .dataset(DatasetBuilder::typed_data("load_case_ids", vec![cases], ids)?);
    type Field = fn(&CaseResult) -> &[[f64; 6]];
    let fields: [(&str, usize, Field); 2] = [
        ("displacements", nodes, |case| &case.displacements),
        ("reactions", nodes, |case| &case.reactions),
    ];
    for (name, count, field) in fields {
        if count == 0 {
            continue;
        }
        if results.iter().any(|case| field(case).len() != count) {
            return Err(format!("Incorrect row count for {name}.").into());
        }
        let values: Vec<_> = results.iter().flat_map(field).copied().collect();
        let shape = vec![cases, count as u64, 6];
        file = file.dataset(DatasetBuilder::typed_data(name, shape, values.as_flattened())?);
    }
    if corners > 0 {
        if results.iter().any(|case| case.shell_resultants.len() != corners) {
            return Err("Incorrect row count for shell_resultants.".into());
        }
        let values: Vec<_> = results.iter().flat_map(|c| &c.shell_resultants).copied().collect();
        let shape = vec![cases, corners as u64, 8];
        file = file.dataset(DatasetBuilder::typed_data("shell_resultants", shape, values.as_flattened())?);
    }
    let mut temp = tempfile::NamedTempFile::new_in(target.parent().ok_or("Missing folder")?)?;
    Hdf5Writer::new(temp.as_file_mut(), WriteOptions::default()).finish(file.into_plan()?)?;
    temp.as_file().sync_all()?;
    temp.persist(target)?;
    Ok(())
}
