use super::{Axes, Node, Positions, Shell, ShellNodes};

fn cross([a, b, c]: [f64; 3], [x, y, z]: [f64; 3]) -> [f64; 3] {
    [b * z - c * y, c * x - a * z, a * y - b * x]
}

fn unit(v: [f64; 3]) -> Result<[f64; 3], &'static str> {
    let length = v[0].hypot(v[1]).hypot(v[2]);
    if !length.is_finite() || length == 0.0 {
        return Err("Check shell corner order and geometry.");
    }
    Ok(v.map(|x| x / length))
}

impl ShellNodes {
    // Use the natural r and s tangents at the midsurface center, including on warped quads.
    pub(super) fn oriented_axes(
        self, nodes: &[Node], changes: &Positions, angle_deg: f64,
    ) -> Result<(Self, Axes), &'static str> {
        if !angle_deg.is_finite() {
            return Err("Enter a finite shell rotation.");
        }
        if self.indices().iter().any(|&i| i >= nodes.len()) {
            return Err("Choose existing shell nodes.");
        }
        let point = |i: usize| changes.get(&i).copied().unwrap_or(nodes[i].position);
        let (r, s): ([f64; 3], [f64; 3]) = match self {
            Self::Triangle(ids) => {
                let [a, b, c] = ids.map(point);
                (std::array::from_fn(|i| b[i] - a[i]), std::array::from_fn(|i| c[i] - a[i]))
            }
            Self::Quad(ids) => {
                let [a, b, c, d] = ids.map(point);
                (
                    std::array::from_fn(|i| ((b[i] - a[i]) + (c[i] - d[i])) * 0.25),
                    std::array::from_fn(|i| ((d[i] - a[i]) + (c[i] - b[i])) * 0.25),
                )
            }
        };
        let mut normal = unit(cross(r, s))?;
        // Allow roundoff in the dimensionless direction cosines of vertical walls.
        const VERTICAL_TOL: f64 = 64.0 * f64::EPSILON;
        let vertical = normal[2].abs() <= VERTICAL_TOL;
        let reverse = if vertical {
            // Fix the wall normal toward -Y, or +X for a wall in the YZ plane.
            if normal[1].abs() <= VERTICAL_TOL { normal[0] < 0.0 } else { normal[1] > 0.0 }
        } else {
            normal[2] < 0.0
        };
        // MITC requires the perimeter winding to agree with axis 3.
        let corners = if reverse {
            normal = normal.map(|v| -v);
            match self {
                Self::Triangle([a, b, c]) => Self::Triangle([a, c, b]),
                Self::Quad([a, b, c, d]) => Self::Quad([a, d, c, b]),
            }
        } else {
            self
        };
        // Project +Z onto vertical walls and +X onto all other shells.
        let reference = if vertical {
            [0.0, 0.0, 1.0]
        } else {
            [1.0, 0.0, 0.0]
        };
        let y = unit(cross(normal, reference))?;
        let x = cross(y, normal);
        let (sin, cos) = angle_deg.to_radians().sin_cos();
        let first = std::array::from_fn(|i| cos * x[i] + sin * y[i]);
        Ok((corners, [first, cross(normal, first), normal]))
    }
}

impl Shell {
    pub(crate) fn set_axes(
        &mut self, angle: Option<f64>, nodes: &[Node], changes: &Positions,
    ) -> Result<(), &'static str> {
        let angle = angle.unwrap_or(self.angle_deg);
        (self.nodes, self.local_axes) = self.nodes.oriented_axes(nodes, changes, angle)?;
        self.angle_deg = angle;
        Ok(())
    }
}
