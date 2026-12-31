pub(crate) mod project;

use std::path::{Path, PathBuf};

use crate::eng::post_processor::SolvedCase;
use crate::models::{ProjectSnapshot, load::LoadCaseId};

pub(crate) fn output_path(path: &Path) -> PathBuf {
    if path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("json")) {
        path.with_extension("h5")
    } else {
        path.with_added_extension("h5")
    }
}

/// FNV-1a over compact model JSON. Detects accidental result mix-ups.
pub(crate) fn model_fingerprint(json: &[u8]) -> u64 {
    json.iter().fold(0xcbf29ce484222325, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3)
    })
}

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

pub(crate) fn read_case<'a>(
    path: &Path,
    model: &'a ProjectSnapshot,
    selected: LoadCaseId,
) -> Result<SolvedCase<'a>, Box<dyn std::error::Error>> {
    let saved = project::saved_model(path)?;
    if saved != project::encode_model(model)? {
        return Err("Save changes and rerun analysis before viewing output.".into());
    }
    let corners = crate::core::domain::geometry::shell::corner_count(&model.shells);
    let (file, ids) = open_results(
        &output_path(path), model_fingerprint(&saved), model.nodes.len(), corners,
        model.loads.ids(),
    ).map_err(|e| format!("Cannot read results. {e} Run analysis again."))?;
    let row = ids.iter().position(|&id| id == selected.0)
        .ok_or("Run analysis for the selected load case first.")?;
    let field = file.dataset("displacements")?;
    let mut slice = hdf5_reader::SliceInfo::all(3);
    slice.selections[0] = hdf5_reader::SliceInfoElem::Index(row as _);
    let values = field.read_slice::<f64>(&slice)?;
    let data = values.as_slice().ok_or("Invalid displacement layout.")?;
    let shell_resultants = if corners > 0 {
        let field = file.dataset("shell_resultants")?;
        let values = field.read_slice::<f64>(&slice)?;
        let rows = values.as_slice().ok_or("Invalid shell resultant layout.")?;
        rows.as_chunks::<8>().0.to_vec()
    } else {
        Vec::new()
    };
    Ok(SolvedCase::new(model, selected, data.as_chunks::<6>().0.to_vec(), shell_resultants)?)
}
