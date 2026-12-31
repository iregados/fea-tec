use crate::eng::fem_solver::api::Error;
use crate::models::ProjectSnapshot;

/// Identifies the affected model item when the solver reports an error.
pub(super) fn solver_message(model: &ProjectSnapshot, error: Error) -> String {
    match error {
        Error::InvalidShell(id) => match model.shells.get(id) {
            Some(shell) => format!("Check geometry, material and section for shell {}.", shell.label),
            None => format!("Check geometry, material and section for shell {}.", id.0),
        },
        Error::EmptyProblem => "Add nodes before running analysis.".into(),
        Error::InvalidNode(id) => format!("Check node {} and its local axes.", id.0),
        Error::InvalidFrame(id) => match model.frames.get(id) {
            Some(frame) => format!("Check geometry for frame {}.", frame.label),
            None => format!("Check geometry for frame {}.", id.0),
        },
        Error::InvalidProperties(id) => match model.frames.get(id) {
            Some(frame) => format!("Check the material and section for frame {}.", frame.label),
            None => format!("Check the material and section for frame {}.", id.0),
        },
        Error::InvalidSelection => "Check the selected load cases.".into(),
        Error::InvalidLoadCase(id) => match model.loads.get(id) {
            Some(case) => format!("Check loads in {}.", case.name),
            None => format!("Check loads in case {}.", id.0),
        },
        Error::TooLarge => "The model exceeds the solver size limit.".into(),
        Error::Assembly => "Could not assemble the stiffness matrix.".into(),
        Error::NotPositiveDefinite => "Check restraints and connectivity for instability.".into(),
        Error::NonFiniteResult => "The solver returned non-finite results.".into(),
    }
}
