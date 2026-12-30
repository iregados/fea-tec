use futures_signals::signal::{Mutable, ReadOnlyMutable};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct MaterialId(pub(crate) u64);

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Material {
    pub(crate) id: MaterialId,
    pub(crate) name: String,
    pub(crate) young_mpa: f64,
    pub(crate) shear_mpa: f64,
    pub(crate) poisson: f64,
    pub(crate) gamma_kn_m3: f64,
}

impl Material {
    /// Isotropic linear-elastic shear modulus `G = E / (2 * (1 + ν))` in MPa.
    /// Returns `None` unless `E > 0`, `-1 < ν < 0.5`, and the result is finite and positive.
    pub(crate) fn isotropic_shear_mpa(young_mpa: f64, poisson: f64) -> Option<f64> {
        if !young_mpa.is_finite()
            || young_mpa <= 0.0
            || !poisson.is_finite()
            || poisson <= -1.0
            || poisson >= 0.5
        {
            return None;
        }
        let g = young_mpa / (2.0 * (1.0 + poisson));
        (g.is_finite() && g > 0.0).then_some(g)
    }
}

#[derive(Default)]
pub(crate) struct Materials(Mutable<Vec<Material>>);

impl Materials {
    pub(crate) fn items(&self) -> ReadOnlyMutable<Vec<Material>> {
        self.0.read_only()
    }

    pub(crate) fn replace(&self, items: Vec<Material>) {
        self.0.set(items);
    }
}
