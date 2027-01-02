use crate::core::util::is_positive;
use crate::models::{
    ProjectSnapshot,
    geometry::{Axes, Frame, FrameId, Node},
    load::{LoadCoordSystem, LoadCase},
    definitions::material::Material,
    definitions::frame_section::FrameSection,
};
use super::super::api::Error;

pub(in crate::eng::fem_solver) struct ResolvedFrame<'a> {
    pub frame: &'a Frame,
    pub start: &'a Node,
    pub end: &'a Node,
    pub length: f64,
    pub principal_axes: Axes,
    pub principal_angle_rad: f64,
    pub rigidity: Rigidity,
}

pub(in crate::eng::fem_solver) struct Rigidity {
    pub ea: f64,
    pub gj: f64,
    pub ei_2: f64,
    pub ei_3: f64,
    pub ga_2: f64,
    pub ga_3: f64,
    pub weight_kn_m: f64,
}

/// Resolve in model order without storing a second copy of the elements.
pub(in crate::eng::fem_solver) fn frames(
    model: &ProjectSnapshot,
) -> impl Iterator<Item = (FrameId, Result<ResolvedFrame<'_>, Error>)> {
    model.frames.iter().map(move |(id, frame)| {
        let resolved = (|| {
            let [a, b] = frame.nodes;
            let start = model.nodes.get(a).ok_or(Error::InvalidNode(a))?;
            let end = model.nodes.get(b).ok_or(Error::InvalidNode(b))?;
            let length = frame_length(start.position, end.position, frame.local_axes)
                .ok_or(Error::InvalidFrame(id))?;
            let invalid = Error::InvalidProperties(id);
            let property = model.frame_properties.get(id).ok_or(invalid)?;
            let material = property.material.and_then(|id| model.materials.get(id)).ok_or(invalid)?;
            let section = property.section.and_then(|id| model.frame_sections.get(id)).ok_or(invalid)?;
            let rigidity = rigidity(material, section).ok_or(invalid)?;
            let principal_angle_rad = section.geometry.properties().principal_angle_rad;
            let principal_axes = rotate_axes(frame.local_axes, principal_angle_rad);
            Ok(ResolvedFrame {
                frame,
                start,
                end,
                length,
                principal_axes,
                principal_angle_rad,
                rigidity,
            })
        })();
        (id, resolved)
    })
}

fn rotate_axes([axis1, axis2, axis3]: Axes, angle_rad: f64) -> Axes {
    if angle_rad == 0.0 {
        return [axis1, axis2, axis3];
    }
    let (s, c) = angle_rad.sin_cos();
    let p2 = std::array::from_fn(|i| c * axis2[i] + s * axis3[i]);
    let p3 = std::array::from_fn(|i| -s * axis2[i] + c * axis3[i]);
    [axis1, p2, p3]
}

fn rigidity(material: &Material, section: &FrameSection) -> Option<Rigidity> {
    let s = section.geometry.properties();
    let e = material.young * 1_000.0; // MPa to kN/m²
    let g = material.shear * 1_000.0; // MPa to kN/m²
    if !is_positive(e) || !is_positive(g) || !s.principal_angle_rad.is_finite() {
        return None;
    }
    let r = Rigidity {
        ea: e * s.area,
        gj: g * s.torsion_constant,
        ei_2: e * s.principal[0],
        ei_3: e * s.principal[1],
        ga_2: g * s.principal_shear_areas[0],
        ga_3: g * s.principal_shear_areas[1],
        weight_kn_m: material.gamma * s.area,
    };
    if [r.ea, r.gj, r.ei_2, r.ei_3, r.ga_2, r.ga_3]
        .iter().any(|&v| !is_positive(v))
        || !r.weight_kn_m.is_finite() || r.weight_kn_m < 0.0
    {
        return None;
    }
    Some(r)
}

// Tolerates f64 roundoff in user-supplied or rotated orthonormal frame bases.
pub(in crate::eng::fem_solver) const AXES_TOL: f64 = 1e-6;

pub(in crate::eng::fem_solver) fn frame_length(start: [f64; 3], end: [f64; 3], axes: Axes) -> Option<f64> {
    let [dx, dy, dz] = std::array::from_fn(|i| end[i] - start[i]);
    let length = dx.hypot(dy).hypot(dz);
    if length == 0.0 || !length.is_finite() || axes.iter().flatten().any(|v| !v.is_finite()) {
        return None;
    }
    let dir = [dx / length, dy / length, dz / length];
    let aligned = (0..3).all(|i| (axes[0][i] - dir[i]).abs() <= AXES_TOL);
    (aligned && valid_transverse_axes(axes)).then_some(length)
}

pub(in crate::eng::fem_solver) fn valid_node_axes(axes: Axes) -> bool {
    let [x, y, z] = axes[0];
    axes.iter().flatten().all(|v| v.is_finite())
        && (x * x + y * y + z * z - 1.0).abs() <= AXES_TOL
        && valid_transverse_axes(axes)
}

fn valid_transverse_axes([axis1, axis2, axis3]: Axes) -> bool {
    let axis2_norm_ok = ((axis2[0] * axis2[0] + axis2[1] * axis2[1] + axis2[2] * axis2[2]) - 1.0).abs() <= AXES_TOL;
    let axes12_ortho = (axis1[0] * axis2[0] + axis1[1] * axis2[1] + axis1[2] * axis2[2]).abs() <= AXES_TOL;
    let cross = [
        axis1[1] * axis2[2] - axis1[2] * axis2[1],
        axis1[2] * axis2[0] - axis1[0] * axis2[2],
        axis1[0] * axis2[1] - axis1[1] * axis2[0],
    ];
    let axis3_ok = (0..3).all(|i| (cross[i] - axis3[i]).abs() <= AXES_TOL);
    axis2_norm_ok && axes12_ortho && axis3_ok
}

pub(in crate::eng::fem_solver) fn frame_line_load(
    case: &LoadCase,
    frame: FrameId,
    axes: Axes,
    weight_kn_m: f64,
) -> [f64; 3] {
    let [axis1, axis2, axis3] = axes;
    let mut q = [0.0, 0.0, -case.self_weight_factor * weight_kn_m];
    if let Some(load) = case.frame_loads.get(frame) {
        for (i, value) in q.iter_mut().enumerate() {
            *value += match load.coord {
                LoadCoordSystem::Global => load.get(i),
                LoadCoordSystem::Local => axis1[i] * load.uniform[0] + axis2[i] * load.uniform[1]
                    + axis3[i] * load.uniform[2],
            };
        }
    }
    q
}

pub(in crate::eng::fem_solver) fn shear_parameter(ei: f64, ga: f64, l: f64) -> f64 {
    12.0 * ei / (ga * l * l)
}

pub(in crate::eng::fem_solver) fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
