pub(crate) const INTERVALS: usize = 10;

#[derive(Clone, Copy, Debug)]
pub(crate) struct DeformedExtremum {
    /// Distance along the frame from its first node, in metres.
    pub(crate) distance_m: f64,
    /// Displacement magnitude |u| in metres.
    pub(crate) value_m: f64,
}

#[derive(Debug)]
pub(crate) struct DeformedFrame {
    pub(crate) ends: [[f64; 3]; 2],
    /// Cubic Bézier controls for global displacement in metres.
    pub(crate) displacement: [[f64; 3]; 4],
    pub(crate) length_m: f64,
    pub(crate) min: DeformedExtremum,
    pub(crate) max: DeformedExtremum,
}

pub(crate) fn displacement_magnitude(displacement: [[f64; 3]; 4], t: f64) -> f64 {
    let [a, b, c, d] = displacement;
    let s = 1.0 - t;
    let [x, y, z] = std::array::from_fn(|i| {
        s * s * s * a[i] + 3.0 * s * t * (s * b[i] + t * c[i]) + t * t * t * d[i]
    });
    x.hypot(y).hypot(z)
}

impl DeformedFrame {
    pub(crate) fn magnitude_at(&self, t: f64) -> f64 {
        displacement_magnitude(self.displacement, t)
    }

    pub(crate) fn magnitudes(&self) -> impl Iterator<Item = f64> {
        (0..=INTERVALS).map(move |k| self.magnitude_at(k as f64 / INTERVALS as f64))
    }

    pub(crate) fn display_controls(&self, scale: f64) -> [[f64; 3]; 4] {
        let [a, b] = self.ends;
        std::array::from_fn(|k| {
            let t = k as f64 / 3.0;
            std::array::from_fn(|i| (1.0 - t) * a[i] + t * b[i] + scale * self.displacement[k][i])
        })
    }
}
