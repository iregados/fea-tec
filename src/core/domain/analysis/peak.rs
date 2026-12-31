use crate::eng::fem_solver::api::CaseResult;
use crate::models::output::peak::Peak;

/// Finds peak translation and reaction magnitudes.
pub(crate) fn peak(result: &CaseResult) -> Peak {
    Peak {
        translation: peak_magnitude(&result.displacements),
        reaction: peak_magnitude(&result.reactions),
    }
}

fn peak_magnitude(values: &[[f64; 6]]) -> f64 {
    values
        .iter()
        .map(|v| v[0].hypot(v[1]).hypot(v[2]))
        .fold(0.0, f64::max)
}
