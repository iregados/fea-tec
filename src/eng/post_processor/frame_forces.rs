use crate::models::output::forces::frame_force::{
    FrameDiagram, FrameForceComponent, FrameForceExtremum, FrameForceSample, INTERVALS,
};
use crate::eng::{fem_solver::api::Error, frame::{dot, frames, frame_line_load, shear_parameter}};
use super::SolvedCase;

/// Evaluate Timoshenko section forces (kN) or moments (kN·m) along each frame
/// at `INTERVALS + 1` stations using global displacements (m, rad) and applied line loads.
pub(crate) fn frame_diagrams(
    result: &SolvedCase<'_>,
    component: FrameForceComponent,
) -> Result<Vec<FrameDiagram>, Error> {
    let SolvedCase { model, case, displacements, .. } = result;
    if !case.self_weight_factor.is_finite() {
        return Err(Error::InvalidLoadCase(case.id));
    }
    let mut diagrams = Vec::with_capacity(model.frames.len());
    for (frame_id, element) in frames(model) {
        let element = element?;
        let frame = element.frame;
        let [a, b] = frame.nodes;
        let (start, end) = (element.start.position, element.end.position);
        let length = element.length;
        let r = element.rigidity;
        let q_global = frame_line_load(case, frame_id, frame.local_axes, r.weight_kn_m);

        let [axis1, axis2, axis3] = frame.local_axes;
        let a_idx = model.nodes.dense_index(a).ok_or(Error::InvalidNode(a))?;
        let b_idx = model.nodes.dense_index(b).ok_or(Error::InvalidNode(b))?;
        let u = displacements[a_idx];
        let v = displacements[b_idx];
        let u_minus_v = std::array::from_fn(|i| u[i] - v[i]);
        let u_rot = [u[3], u[4], u[5]];
        let v_rot = [v[3], v[4], v[5]];

        use FrameForceComponent::{M2, M3, P, T, V2, V3};
        // Coefficients in metres from midspan. Positive forces act on the
        // positive local 1 face, so P' = -q1, V2' = -q2 and V3' = -q3.
        let (direction, [constant, linear, quadratic]) = match component {
            P => (axis3, [-r.ea / length * dot(u_minus_v, axis1), -dot(q_global, axis1), 0.0]),
            T => {
                let twist = std::array::from_fn(|i| v_rot[i] - u_rot[i]);
                (axis2, [r.gj / length * dot(twist, axis1), 0.0, 0.0])
            }
            V2 | V3 | M2 | M3 => {
                let [_, p2, p3] = element.principal_axes;
                let plane = |transverse, axis, ei, ga, sign: f64| {
                    let phi = shear_parameter(ei, ga, length);
                    let du = dot(u_minus_v, transverse);
                    let rotation_a = dot(u_rot, axis);
                    let rotation_b = dot(v_rot, axis);
                    let q = dot(q_global, transverse);
                    let shear = -6.0 * ei / (length * length * (1.0 + phi))
                        * (2.0 * du / length + sign * (rotation_a + rotation_b));
                    let mean = sign * ei / length * (rotation_b - rotation_a);
                    let mid = mean - q * length * length / 24.0;
                    ([shear, -q, 0.0], [mid, -shear, q / 2.0])
                };
                // Rotation about +3 bends toward +2, while rotation about +2 bends toward -3.
                let (v2p, m3p) = plane(p2, p3, r.ei_3, r.ga_2, 1.0);
                let (v3p, m2p) = plane(p3, p2, r.ei_2, r.ga_3, -1.0);
                let (s, c) = element.principal_angle_rad.sin_cos();
                let combine = |a: [f64; 3], b: [f64; 3], ka: f64, kb: f64| {
                    [ka * a[0] + kb * b[0], ka * a[1] + kb * b[1], ka * a[2] + kb * b[2]]
                };
                match component {
                    V2 => (axis2, combine(v2p, v3p, c, -s)),
                    V3 => (axis3, combine(v2p, v3p, s, c)),
                    // Report sagging as positive in both planes; draw positive moments on the tension side.
                    M2 => (axis3.map(|v| -v), combine(m2p, m3p, c, s)),
                    M3 => (axis2.map(|v| -v), combine(m2p, m3p, -s, c)),
                    P | T => unreachable!(),
                }
            }
        };

        let value_at = |s: f64| constant + s * (linear + s * quadratic);
        let mut samples = Vec::with_capacity(INTERVALS + 1);
        for k in 0..=INTERVALS {
            let xi = k as f64 / INTERVALS as f64;
            let position = std::array::from_fn(|i| start[i] + xi * (end[i] - start[i]));
            let s = (xi - 0.5) * length;
            let value = value_at(s);
            if position.iter().any(|p| !p.is_finite()) || !value.is_finite() {
                return Err(Error::NonFiniteResult);
            }
            samples.push(FrameForceSample { position, value });
        }

        let first = FrameForceExtremum {
            distance_m: 0.0,
            value: samples[0].value,
        };
        let last = FrameForceExtremum {
            distance_m: length,
            value: samples[INTERVALS].value,
        };
        let mut min = if last.value < first.value { last } else { first };
        let mut max = if last.value > first.value { last } else { first };

        // Only a quadratic can turn inside the frame, where linear + 2 * quadratic * s = 0.
        if quadratic != 0.0 {
            let s = -linear / (2.0 * quadratic);
            if s.abs() < length / 2.0 {
                let value = value_at(s);
                if !value.is_finite() {
                    return Err(Error::NonFiniteResult);
                }
                let vertex = FrameForceExtremum {
                    distance_m: length / 2.0 + s,
                    value,
                };
                if value < min.value {
                    min = vertex;
                } else if value > max.value {
                    max = vertex;
                }
            }
        }

        diagrams.push(FrameDiagram {
            length_m: length,
            direction,
            samples,
            min,
            max,
        });
    }

    Ok(diagrams)
}
