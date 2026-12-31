use crate::core::domain::output::deformed::frame_deformed::displacement_magnitude;
use crate::models::{
    output::deformed::{DeformedExtremum, DeformedFrame},
    geometry::Axes,
};
use crate::eng::{fem_solver::api::Error, frame::{self, Rigidity, dot, shear_parameter}};
use super::SolvedCase;

pub(super) fn deformed_frames(result: &SolvedCase<'_>) -> Result<Vec<DeformedFrame>, Error> {
    let mut frames = Vec::with_capacity(result.model.frames.len());
    for (_, element) in frame::frames(result.model) {
        let element = element?;
        let [a, b] = element.frame.nodes;
        let a_idx = result.model.nodes.dense_index(a).ok_or(Error::InvalidNode(a))?;
        let b_idx = result.model.nodes.dense_index(b).ok_or(Error::InvalidNode(b))?;
        frames.push(frame_deformed(
            element.principal_axes, [element.start.position, element.end.position],
            [result.displacements[a_idx], result.displacements[b_idx]], element.length, &element.rigidity,
        )?);
    }
    Ok(frames)
}

fn frame_deformed(
    principal_axes: Axes,
    [start, end]: [[f64; 3]; 2],
    [u, v]: [[f64; 6]; 2],
    length: f64,
    r: &Rigidity,
) -> Result<DeformedFrame, Error> {
    let [_, axis2, axis3] = principal_axes;
    let delta = std::array::from_fn(|i| v[i] - u[i]);
    let rotation = |d: [f64; 6], axis| dot([d[3], d[4], d[5]], axis);
    // Positive local R3 bends toward +2, positive R2 toward −3.
    let d2 = bending_offset(
        dot(delta, axis2), length * rotation(u, axis3), length * rotation(v, axis3),
        shear_parameter(r.ei_3, r.ga_2, length),
    );
    let d3 = bending_offset(
        dot(delta, axis3), -length * rotation(u, axis2), -length * rotation(v, axis2),
        shear_parameter(r.ei_2, r.ga_3, length),
    );

    let displacement = [
        [u[0], u[1], u[2]],
        std::array::from_fn(|i| u[i] + delta[i] / 3.0 + d2[0] * axis2[i] + d3[0] * axis3[i]),
        std::array::from_fn(|i| v[i] - delta[i] / 3.0 + d2[1] * axis2[i] + d3[1] * axis3[i]),
        [v[0], v[1], v[2]],
    ];
    if displacement.iter().flatten().any(|value| !value.is_finite()) {
        return Err(Error::NonFiniteResult);
    }
    let (min, max) = displacement_extrema(displacement, length)?;
    Ok(DeformedFrame { ends: [start, end], displacement, length_m: length, min, max })
}

const EXTREMUM_SAMPLES: usize = 100;
const REFINE_STEPS: usize = 25;
const INV_PHI: f64 = 0.618_033_988_749_894_9;

fn displacement_extrema(
    displacement: [[f64; 3]; 4],
    length_m: f64,
) -> Result<(DeformedExtremum, DeformedExtremum), Error> {
    let mut values = [0.0_f64; EXTREMUM_SAMPLES + 1];
    for (k, slot) in values.iter_mut().enumerate() {
        let val = displacement_magnitude(displacement, k as f64 / EXTREMUM_SAMPLES as f64);
        if !val.is_finite() {
            return Err(Error::NonFiniteResult);
        }
        *slot = val;
    }

    let first = (0.0, values[0]);
    let last = (1.0, values[EXTREMUM_SAMPLES]);
    let mut min = if last.1 < first.1 { last } else { first };
    let mut max = if last.1 > first.1 { last } else { first };

    for i in 1..EXTREMUM_SAMPLES {
        let (prev, curr, next) = (values[i - 1], values[i], values[i + 1]);
        let is_max = curr >= prev && curr >= next && (curr > prev || curr > next);
        let is_min = curr <= prev && curr <= next && (curr < prev || curr < next);
        if !is_max && !is_min {
            continue;
        }
        let a = (i - 1) as f64 / EXTREMUM_SAMPLES as f64;
        let b = (i + 1) as f64 / EXTREMUM_SAMPLES as f64;
        let (t, val) = refine_extremum(displacement, a, b, is_max);
        if !val.is_finite() {
            return Err(Error::NonFiniteResult);
        }
        if is_max && val > max.1 {
            max = (t, val);
        } else if is_min && val < min.1 {
            min = (t, val);
        }
    }

    Ok((
        DeformedExtremum { distance_m: min.0 * length_m, value_m: min.1 },
        DeformedExtremum { distance_m: max.0 * length_m, value_m: max.1 },
    ))
}

fn refine_extremum(displacement: [[f64; 3]; 4], mut a: f64, mut b: f64, maximize: bool) -> (f64, f64) {
    let mut c = b - INV_PHI * (b - a);
    let mut d = a + INV_PHI * (b - a);
    let mut fc = displacement_magnitude(displacement, c);
    let mut fd = displacement_magnitude(displacement, d);

    for _ in 0..REFINE_STEPS {
        let pick_left = if maximize { fc > fd } else { fc < fd };
        if pick_left {
            b = d;
            d = c;
            fd = fc;
            c = b - INV_PHI * (b - a);
            fc = displacement_magnitude(displacement, c);
        } else {
            a = c;
            c = d;
            fc = fd;
            d = a + INV_PHI * (b - a);
            fd = displacement_magnitude(displacement, d);
        }
    }

    let mid = 0.5 * (a + b);
    (mid, displacement_magnitude(displacement, mid))
}

/// Timoshenko displacement relative to the translated chord. Both end
/// rotations are multiplied by the undeformed length. Only the cubic
/// correction depends on shear flexibility.
fn bending_offset(delta: f64, a: f64, b: f64, phi: f64) -> [f64; 2] {
    let symmetric = (a - b) * 0.5;
    let antisymmetric = ((a + b) * 0.5 - delta) / (1.0 + phi);
    // Inner Bézier offsets for t(1-t)[symmetric + (1-2t) antisymmetric].
    [(symmetric + antisymmetric) / 3.0, (symmetric - antisymmetric) / 3.0]
}
