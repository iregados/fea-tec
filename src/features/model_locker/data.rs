use std::path::{Path, PathBuf};

use super::domain::Output;
use crate::core::data::{open_results, output_path};
use crate::models::load::LoadCaseId;

#[derive(Clone, Copy)]
pub(crate) struct ResultFiles {
    pub(super) identify: fn(PathBuf) -> std::io::Result<Output>,
    pub(super) current: fn(&Path, u64, usize, usize, Vec<LoadCaseId>) -> Option<Output>,
    pub(super) remove: fn(&Output) -> Result<(), String>,
}

impl ResultFiles {
    pub(crate) fn local() -> Self {
        Self { identify, current: current_output, remove }
    }
}

fn identify(path: PathBuf) -> std::io::Result<Output> {
    let metadata = path.metadata()?;
    Ok(Output { path, modified: metadata.modified()?, bytes: metadata.len() })
}

fn current_output(
    path: &Path, fingerprint: u64, nodes: usize, corners: usize, cases: Vec<LoadCaseId>,
) -> Option<Output> {
    let output = identify(output_path(path)).ok()?;
    open_results(&output.path, fingerprint, nodes, corners, cases.into_iter()).ok()?;
    Some(output)
}

fn remove(output: &Output) -> Result<(), String> {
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
