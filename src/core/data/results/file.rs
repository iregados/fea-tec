use std::path::Path;

use crate::models::load::LoadCaseId;

/// Opens the result file and checks the model fingerprint, case IDs and dataset shapes.
pub(crate) fn open_results(
    path: &Path,
    fingerprint: u64,
    nodes: usize,
    corners: usize,
    mut cases: impl Iterator<Item = LoadCaseId>,
) -> Result<(hdf5_reader::Hdf5File, Vec<u64>), Box<dyn std::error::Error>> {
    let file = hdf5_reader::Hdf5File::open(path)?;
    let stored = file.dataset("model_fingerprint")?.read_array::<u64>()?;
    if stored.shape() != [1] || stored[0] != fingerprint {
        return Err("Output does not match this model.".into());
    }
    let ids = file.dataset("load_case_ids")?.read_array::<u64>()?;
    let shape = [ids.len() as u64, nodes as u64, 6];
    if ids.ndim() != 1 || ids.is_empty()
        || ids.iter().any(|&id| !cases.any(|case| case.0 == id))
        || file.dataset("displacements")?.shape() != shape
        || file.dataset("reactions")?.shape() != shape
        || (corners > 0 && file.dataset("shell_resultants")?.shape() != [shape[0], corners as u64, 8])
    {
        return Err("Invalid result layout.".into());
    }
    Ok((file, ids.iter().copied().collect()))
}
