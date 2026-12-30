use faer::sparse::{SparseColMat, Triplet};

use super::{
    Error,
    equations::Equations,
    frame::{local_matrix::Matrix, rotation},
};
use crate::models::geometry::Axes;

pub(super) type Stiffness = SparseColMat<u32, f64>;
/// Full constrained DOF, free equation, stiffness coefficient.
pub(super) type Coupling = (u32, u32, f64);

#[derive(Default)]
pub(super) struct Assembly {
    lower: Vec<Triplet<u32, u32, f64>>,
    coupling: Vec<Coupling>,
}

impl Assembly {
    #[inline]
    pub(super) fn add_lower<T>(
        &mut self,
        equations: &Equations,
        nodes: &[usize],
        emit_lower: impl FnOnce(&mut dyn FnMut(usize, usize, f64)) -> Result<T, Error>,
    ) -> Result<T, Error> {
        let mut valid = true;
        let mut push = |i: usize, j: usize, value: f64| {
            if value == 0.0 {
                return;
            }
            valid &= value.is_finite();
            let a = 6 * nodes[i / 6] + i % 6;
            let b = 6 * nodes[j / 6] + j % 6;
            match (equations.free[a], equations.free[b]) {
                (Some(r), Some(c)) => {
                    // Connectivity can run opposite to equation numbering.
                    self.lower.push(Triplet::new(r.max(c), r.min(c), value));
                }
                (None, Some(c)) => self.coupling.push((a as u32, c, value)),
                (Some(r), None) => self.coupling.push((b as u32, r, value)),
                (None, None) => {}
            }
        };
        let output = emit_lower(&mut push)?;
        if !valid {
            return Err(Error::Assembly);
        }
        Ok(output)
    }

    pub fn add_frame(
        &mut self,
        equations: &Equations,
        nodes: [usize; 2],
        k: &Matrix,
        frame_axes: Axes,
        node_axes: [Axes; 2],
    ) -> Result<(), Error> {
        self.add_lower(equations, &nodes, |push| {
            rotation::lower(k, frame_axes, node_axes[0], node_axes[1], push);
            Ok(())
        })
    }

    pub fn finish(self, n: usize) -> Result<(Stiffness, Vec<Coupling>), Error> {
        if self.lower.len() > i32::MAX as usize {
            return Err(Error::TooLarge);
        }
        // faer sums shared entries while compressing to column storage.
        let k = Stiffness::try_new_from_triplets(n, n, &self.lower).map_err(|_| Error::Assembly)?;
        if k.val().iter().any(|v| !v.is_finite()) {
            return Err(Error::Assembly);
        }
        Ok((k, self.coupling))
    }
}
