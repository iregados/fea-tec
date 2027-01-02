use std::path::{Path, PathBuf};

use super::{open_results, output_path};
use crate::core::domain::model_lock::ResultFile;
use crate::models::load::LoadCaseId;

#[derive(Clone, Copy)]
pub(crate) struct ResultFiles {
    pub(crate) identify: fn(PathBuf) -> std::io::Result<ResultFile>,
    pub(crate) current: fn(&Path, u64, usize, usize, Vec<LoadCaseId>) -> Option<ResultFile>,
    pub(crate) remove: fn(&ResultFile) -> Result<(), String>,
}

impl ResultFiles {
    pub(crate) fn local() -> Self {
        Self { identify, current: current_output, remove }
    }
}

fn identify(path: PathBuf) -> std::io::Result<ResultFile> {
    let metadata = path.metadata()?;
    Ok(ResultFile { path, modified: metadata.modified()?, bytes: metadata.len() })
}

fn current_output(
    path: &Path, fingerprint: u64, nodes: usize, corners: usize, cases: Vec<LoadCaseId>,
) -> Option<ResultFile> {
    let output = identify(output_path(path)).ok()?;
    open_results(&output.path, fingerprint, nodes, corners, cases.into_iter()).ok()?;
    Some(output)
}

fn remove(output: &ResultFile) -> Result<(), String> {
    let path = &output.path;
    let result = identify(path.clone()).and_then(|current| {
        if current.modified != output.modified || current.bytes != output.bytes {
            return Err(std::io::Error::other("Results changed externally. Reopen the model."));
        }
        std::fs::remove_file(path)
    });
    match result {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("Could not delete {}. {error}", path.display())),
    }
}
