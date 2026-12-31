use crate::eng::fem_solver::api::Error;
use crate::models::{
    geometry::{Axes, ShellNodes},
    output::forces::shell_force::{ShellContour, ShellForceComponent, ShellForceCorner, ShellForceCorners},
};
use super::SolvedCase;

/// Column index in `[F11, F22, F12, M11, M22, M12, V13, V23]`.
const fn component_index(component: ShellForceComponent) -> usize {
    match component {
        ShellForceComponent::F11 => 0,
        ShellForceComponent::F22 => 1,
        ShellForceComponent::F12 => 2,
        ShellForceComponent::M11 => 3,
        ShellForceComponent::M22 => 4,
        ShellForceComponent::M12 => 5,
        ShellForceComponent::V13 => 6,
        ShellForceComponent::V23 => 7,
    }
}

#[inline]
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Fit the least-squares linear gradient `(df/dx, df/dy)` over centered local offsets `(xs, ys)`.
fn linear_gradient(xs: &[f64], ys: &[f64], values: &[f64]) -> (f64, f64) {
    let n = values.len() as f64;
    let mean = values.iter().sum::<f64>() / n;
    let mut s_xx = 0.0;
    let mut s_xy = 0.0;
    let mut s_yy = 0.0;
    let mut b_x = 0.0;
    let mut b_y = 0.0;
    for ((&x, &y), &v) in xs.iter().zip(ys).zip(values) {
        let dv = v - mean;
        s_xx += x * x;
        s_xy += x * y;
        s_yy += y * y;
        b_x += x * dv;
        b_y += y * dv;
    }
    let det = s_xx * s_yy - s_xy * s_xy;
    if !det.is_finite() || det <= 1e-24 * (s_xx + s_yy).powi(2) {
        return (0.0, 0.0);
    }
    ((s_yy * b_x - s_xy * b_y) / det, (s_xx * b_y - s_xy * b_x) / det)
}

fn corner_values(
    positions: &[[f64; 3]],
    axes: Axes,
    rows: &[[f64; 8]],
    component: ShellForceComponent,
) -> Result<[f64; 4], Error> {
    let n = rows.len();
    let mut out = [0.0; 4];
    match component {
        ShellForceComponent::F11
        | ShellForceComponent::F22
        | ShellForceComponent::F12
        | ShellForceComponent::V13
        | ShellForceComponent::V23 => {
            let idx = component_index(component);
            for (dst, row) in out[..n].iter_mut().zip(rows) {
                if !row[idx].is_finite() {
                    return Err(Error::NonFiniteResult);
                }
                *dst = row[idx];
            }
            return Ok(out);
        }
        ShellForceComponent::M12 => {
            for (dst, row) in out[..n].iter_mut().zip(rows) {
                if !row[5].is_finite() {
                    return Err(Error::NonFiniteResult);
                }
                *dst = -row[5];
            }
            return Ok(out);
        }
        ShellForceComponent::M11 | ShellForceComponent::M22 => {}
    }

    let mut center = [0.0; 3];
    for p in positions {
        for c in 0..3 {
            center[c] += p[c];
        }
    }
    let inv_n = 1.0 / n as f64;
    for c in &mut center {
        *c *= inv_n;
    }

    let mut xs = [0.0; 4];
    let mut ys = [0.0; 4];
    let mut m_diag = [0.0; 4];
    let mut m12 = [0.0; 4];
    let mut mean_v = 0.0;
    let is_m11 = matches!(component, ShellForceComponent::M11);
    let m_idx = if is_m11 { 3 } else { 4 };
    let v_idx = if is_m11 { 6 } else { 7 };

    for k in 0..n {
        if !rows[k][m_idx].is_finite() || !rows[k][5].is_finite() || !rows[k][v_idx].is_finite() {
            return Err(Error::NonFiniteResult);
        }
        let d = [
            positions[k][0] - center[0],
            positions[k][1] - center[1],
            positions[k][2] - center[2],
        ];
        xs[k] = dot(d, axes[0]);
        ys[k] = dot(d, axes[1]);
        m_diag[k] = -rows[k][m_idx];
        m12[k] = -rows[k][5];
        mean_v += rows[k][v_idx];
    }
    mean_v *= inv_n;

    let (gx_m, gy_m) = linear_gradient(&xs[..n], &ys[..n], &m_diag[..n]);
    let (gx_12, gy_12) = linear_gradient(&xs[..n], &ys[..n], &m12[..n]);
    let (delta_g, offsets) = if is_m11 {
        ((-mean_v - gy_12) - gx_m, &xs[..n])
    } else {
        ((-mean_v - gx_12) - gy_m, &ys[..n])
    };

    for k in 0..n {
        let val = m_diag[k] + delta_g * offsets[k];
        if !val.is_finite() {
            return Err(Error::NonFiniteResult);
        }
        out[k] = val;
    }
    Ok(out)
}

/// Build unaveraged per-shell contours for `component` from recovered HDF5 shell resultants.
/// Negates `M11`, `M22`, and `M12` from Bathe's top-tension-positive HDF5 convention
/// to sagging-positive (bottom-tension-positive) for display, and applies per-element
/// equilibrium recovery (`dM11/dx1 + dM12/dx2 = -V13`, `dM22/dx2 + dM12/dx1 = -V23`)
/// for `M11` and `M22`.
pub(crate) fn shell_contours(
    result: &SolvedCase<'_>,
    component: ShellForceComponent,
) -> Result<Vec<ShellContour>, Error> {
    let SolvedCase { model, shell_resultants, .. } = result;
    if shell_resultants.len() != crate::core::domain::geometry::shell::corner_count(&model.shells) {
        return Err(Error::NonFiniteResult);
    }

    let mut contours = Vec::with_capacity(model.shells.len());
    let mut offset = 0;

    let position = |id: crate::models::NodeId| -> Result<[f64; 3], Error> {
        let node = model.nodes.get(id).ok_or(Error::InvalidNode(id))?;
        if node.position.iter().any(|v| !v.is_finite()) {
            return Err(Error::NonFiniteResult);
        }
        Ok(node.position)
    };

    for (_, shell) in model.shells.iter() {
        let corners = match shell.nodes {
            ShellNodes::Triangle([a, b, c]) => {
                let rows = &shell_resultants[offset..offset + 3];
                offset += 3;
                let pos = [position(a)?, position(b)?, position(c)?];
                let vals = corner_values(&pos, shell.local_axes, rows, component)?;
                ShellForceCorners::Triangle([
                    ShellForceCorner { position: pos[0], value: vals[0] },
                    ShellForceCorner { position: pos[1], value: vals[1] },
                    ShellForceCorner { position: pos[2], value: vals[2] },
                ])
            }
            ShellNodes::Quad([a, b, c, d]) => {
                let rows = &shell_resultants[offset..offset + 4];
                offset += 4;
                let pos = [position(a)?, position(b)?, position(c)?, position(d)?];
                let vals = corner_values(&pos, shell.local_axes, rows, component)?;
                ShellForceCorners::Quad([
                    ShellForceCorner { position: pos[0], value: vals[0] },
                    ShellForceCorner { position: pos[1], value: vals[1] },
                    ShellForceCorner { position: pos[2], value: vals[2] },
                    ShellForceCorner { position: pos[3], value: vals[3] },
                ])
            }
        };

        let slice = corners.as_slice();
        let mut min = slice[0].value;
        let mut max = slice[0].value;
        for c in &slice[1..] {
            min = min.min(c.value);
            max = max.max(c.value);
        }
        contours.push(ShellContour { corners, min, max });
    }

    Ok(contours)
}
