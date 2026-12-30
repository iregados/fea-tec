use crate::eng::fem_solver::api::{CaseResult, Error, solve_linear};
use crate::eng::RunStage;
use std::collections::BTreeSet;
use crate::models::{ProjectSnapshot, load::LoadCaseId};

pub(super) struct Peak {
    pub(super) translation_m: f64,
    pub(super) reaction_kn: f64,
}

fn peak_magnitude(values: &[[f64; 6]]) -> f64 {
    values.iter().map(|v| v[0].hypot(v[1]).hypot(v[2])).fold(0.0, f64::max)
}

pub(super) fn validate_shell_assignments(model: &ProjectSnapshot) -> Result<(), String> {
    for (i, shell) in model.shells.iter().enumerate() {
        if model.shell_properties.get(&i).and_then(|p| p.section).is_none() {
            return Err(format!("Assign a section to shell {} before running analysis.", shell.label));
        }
        if model.shell_properties.get(&i).and_then(|p| p.material).is_none() {
            return Err(format!("Assign a material to shell {} before running analysis.", shell.label));
        }
    }
    Ok(())
}

pub(super) fn solve(
    model: &ProjectSnapshot,
    selected: &BTreeSet<LoadCaseId>,
    report: &mut impl FnMut(RunStage),
) -> Result<Vec<CaseResult>, String> {
    validate_shell_assignments(model)?;
    solve_linear(model, selected, report).map_err(|error| match error {
        Error::InvalidShell(i) => format!("Check geometry, material and section for shell {}.", model.shells[i].label),
        Error::EmptyProblem => "Add nodes before running analysis.".into(),
        Error::InvalidNode(i) => format!("Check node at index {i} and its local axes."),
        Error::InvalidFrame(i) => format!("Check geometry for frame {}.", model.frames[i].label),
        Error::InvalidProperties(i) => {
            format!("Check the material and section for frame {}.", model.frames[i].label)
        }
        Error::InvalidSelection => "Check the selected load cases.".into(),
        Error::InvalidLoadCase(id) => match model.loads.case(id) {
            Some(case) => format!("Check loads in {}.", case.name),
            None => format!("Check loads in case {}.", id.0),
        },
        Error::TooLarge => "The model exceeds the solver size limit.".into(),
        Error::Assembly => "Could not assemble the stiffness matrix.".into(),
        Error::NotPositiveDefinite => "Check restraints and connectivity for instability.".into(),
        Error::NonFiniteResult => "The solver returned non-finite results.".into(),
    })
}

pub(super) fn peak(result: &CaseResult) -> Peak {
    Peak {
        translation_m: peak_magnitude(&result.displacements),
        reaction_kn: peak_magnitude(&result.reactions),
    }
}
