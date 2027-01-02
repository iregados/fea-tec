use std::path::Path;

use crate::core::data::project;
use crate::eng::fem_solver::api::SolvedCase;
use crate::models::{ProjectSnapshot, load::LoadCaseId};

use super::{model_fingerprint, open_results, output_path};

/// Reads displacements and shell resultants for one load case of the saved model.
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
