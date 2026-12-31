use crate::models::output::deformed::{DeformedFrame, INTERVALS};

/// Samples displacement magnitudes along the frame.
pub(crate) fn magnitudes(frame: &DeformedFrame) -> impl Iterator<Item = f64> {
    (0..=INTERVALS).map(move |k| displacement_magnitude(frame.displacement, k as f64 / INTERVALS as f64))
}

/// Evaluates displacement magnitude at a point on the curve.
pub(crate) fn displacement_magnitude(displacement: [[f64; 3]; 4], t: f64) -> f64 {
    let [a, b, c, d] = displacement;
    let s = 1.0 - t;
    let [x, y, z] = std::array::from_fn(|i| {
        s * s * s * a[i] + 3.0 * s * t * (s * b[i] + t * c[i]) + t * t * t * d[i]
    });
    x.hypot(y).hypot(z)
}

/// Builds scaled control points for the deformed frame.
pub(crate) fn display_controls(frame: &DeformedFrame, scale: f64) -> [[f64; 3]; 4] {
    let [a, b] = frame.ends;
    std::array::from_fn(|k| {
        let t = k as f64 / 3.0;
        std::array::from_fn(|i| (1.0 - t) * a[i] + t * b[i] + scale * frame.displacement[k][i])
    })
}
