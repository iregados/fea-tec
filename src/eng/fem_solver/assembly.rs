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

pub(super) struct LowerEmitter<'a> {
    assembly: &'a mut Assembly,
    equations: &'a Equations,
    nodes: &'a [usize],
    valid: bool,
}

impl LowerEmitter<'_> {
    #[inline]
    pub(super) fn push(&mut self, i: usize, j: usize, value: f64) {
        if value == 0.0 {
            return;
        }
        self.valid &= value.is_finite();
        let a = 6 * self.nodes[i / 6] + i % 6;
        let b = 6 * self.nodes[j / 6] + j % 6;
        match (self.equations.free[a], self.equations.free[b]) {
            (Some(r), Some(c)) => {
                // Connectivity can run opposite to equation numbering.
                self.assembly.lower.push(Triplet::new(r.max(c), r.min(c), value));
            }
            (None, Some(c)) => self.assembly.coupling.push((a as u32, c, value)),
            (Some(r), None) => self.assembly.coupling.push((b as u32, r, value)),
            (None, None) => {}
        }
    }

    pub(super) fn finish(self) -> Result<(), Error> {
        if !self.valid {
            return Err(Error::Assembly);
        }
        Ok(())
    }
}

impl Assembly {
    pub(super) fn with_capacity(lower_cap: usize) -> Self {
        Self {
            lower: Vec::with_capacity(lower_cap),
            coupling: Vec::new(),
        }
    }

    pub(super) fn emitter<'a>(
        &'a mut self,
        equations: &'a Equations,
        nodes: &'a [usize],
    ) -> LowerEmitter<'a> {
        LowerEmitter {
            assembly: self,
            equations,
            nodes,
            valid: true,
        }
    }

    pub fn add_frame(
        &mut self,
        equations: &Equations,
        nodes: [usize; 2],
        k: &Matrix,
        frame_axes: Axes,
        node_axes: [Axes; 2],
    ) -> Result<(), Error> {
        let mut emit = self.emitter(equations, &nodes);
        rotation::lower(k, frame_axes, node_axes[0], node_axes[1], |i, j, v| emit.push(i, j, v));
        emit.finish()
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
