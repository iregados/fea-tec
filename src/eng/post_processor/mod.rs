//! Build engineering views from solved displacements and the matching model.
mod frame_deformed;
mod frame_forces;
mod shell_deformed;
mod shell_forces;

pub(crate) use frame_forces::frame_diagrams;
pub(crate) use shell_forces::shell_contours;

use crate::eng::fem_solver::api::Error;
use crate::models::{ProjectSnapshot, output::deformed::DeformedShape, load::{LoadCase, LoadCaseId}};

pub(crate) fn deformed_shape(result: &SolvedCase<'_>) -> Result<DeformedShape, Error> {
    Ok(DeformedShape {
        frames: frame_deformed::deformed_frames(result)?,
        shells: shell_deformed::deformed_shells(result)?,
    })
}

/// One verified HDF5 row, in model node order and global axes (m, rad).
pub(crate) struct SolvedCase<'a> {
    model: &'a ProjectSnapshot,
    case: &'a LoadCase,
    displacements: Vec<[f64; 6]>,
    shell_resultants: Vec<[f64; 8]>,
}

impl<'a> SolvedCase<'a> {
    pub(crate) fn new(
        model: &'a ProjectSnapshot,
        id: LoadCaseId,
        displacements: Vec<[f64; 6]>,
        shell_resultants: Vec<[f64; 8]>,
    ) -> Result<Self, &'static str> {
        let case = model.loads.get(id).ok_or("Unknown result case.")?;
        if model.frames.is_empty() && model.shells.is_empty() {
            return Err("There are no elements to display.");
        }
        if displacements.len() != model.nodes.len() || displacements.iter().flatten().any(|v| !v.is_finite()) {
            return Err("Invalid nodal displacements.");
        }
        if shell_resultants.len() != crate::core::domain::geometry::shell::corner_count(&model.shells)
            || shell_resultants.iter().flatten().any(|v| !v.is_finite())
        {
            return Err("Invalid shell resultants.");
        }
        Ok(Self { model, case, displacements, shell_resultants })
    }

    pub(crate) fn has_frames(&self) -> bool { !self.model.frames.is_empty() }

    pub(crate) fn has_shells(&self) -> bool { !self.model.shells.is_empty() }

    pub(crate) fn name(&self) -> &str { &self.case.name }

    pub(crate) fn into_displacements(self) -> Vec<[f64; 6]> { self.displacements }
}
