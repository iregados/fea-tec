//! Linear static 3D frames and shells. Inputs are borrowed snapshots, in m, kN and radians.
pub(crate) mod api;
mod assembly;
mod equations;
mod frame;
mod loads;
mod post_processor;
mod recovery;
mod shell;
mod solve;

use api::{CaseResult, Error};
use crate::models::{ProjectSnapshot, load::LoadCase};

struct Problem<'a> {
    model: &'a ProjectSnapshot,
    cases: Vec<&'a LoadCase>,
}
