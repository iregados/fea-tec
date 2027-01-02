use faer::{Mat, Side, linalg::solvers::Solve};
use crate::eng::RunStage;
use super::{Error, assembly::Stiffness, equations::Equations};

pub(super) fn system(
    k: Stiffness, equations: &Equations, loads: &Mat<f64>, cases: &[&super::LoadCase],
    report: &mut impl FnMut(RunStage),
) -> Result<Mat<f64>, Error> {
    let mut u = Mat::zeros(equations.count, loads.ncols());
    for (c, case) in cases.iter().enumerate() {
        for (i, &eq) in equations.free.iter().enumerate() {
            let force = loads[(i, c)];
            if !force.is_finite() {
                return Err(Error::InvalidLoadCase(case.id));
            }
            if let Some(row) = eq {
                u[(row as usize, c)] = force;
            }
        }
    }
    if equations.count != 0 {
        const SOLVE_BATCH: usize = 20;
        report(RunStage::Factoring { stored_entries: k.val().len() });
        let factor = k.sp_cholesky(Side::Lower).map_err(|_| Error::NotPositiveDefinite)?;
        let total = cases.len();
        let mut completed = 0;
        while completed < total {
            report(RunStage::Solving { completed, total });
            let count = (total - completed).min(SOLVE_BATCH);
            factor.solve_in_place(u.subcols_mut(completed, count));
            completed += count;
        }
    }
    Ok(u)
}
