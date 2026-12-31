use std::collections::BTreeSet;

use super::{error::solver_message, validation};
use crate::eng::RunStage;
use crate::eng::fem_solver::api::{CaseResult, solve_linear};
use crate::models::{ProjectSnapshot, load::LoadCaseId};

/// Runs linear analysis for the selected load cases.
pub(crate) fn solve(
    model: &ProjectSnapshot,
    selected: &BTreeSet<LoadCaseId>,
    report: &mut impl FnMut(RunStage),
) -> Result<Vec<CaseResult>, String> {
    validation::assignments(model)?;
    solve_linear(model, selected, report).map_err(|error| solver_message(model, error))
}
