#[derive(Clone, Copy, Debug)]
pub(crate) struct DeformedCorner {
    /// Undeformed global node position in metres.
    pub(crate) position: [f64; 3],
    /// Global translations (m) and rotations (rad).
    pub(crate) displacement: [f64; 6],
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum DeformedShellCorners {
    Triangle([DeformedCorner; 3]),
    Quad([DeformedCorner; 4]),
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct DeformedShell {
    pub(crate) corners: DeformedShellCorners,
    /// Longest undeformed perimeter edge in metres.
    pub(crate) max_edge_m: f64,
    /// Peak corner translation magnitude |u| in metres.
    pub(crate) peak_displacement_m: f64,
}

impl DeformedShell {
    pub(crate) fn edge_count(&self) -> usize {
        match self.corners {
            DeformedShellCorners::Triangle(_) => 3,
            DeformedShellCorners::Quad(_) => 4,
        }
    }

    /// Evaluates the 12 control points of a Coons patch for the deformed shell:
    /// `[p0, p1, p2, p3, b1, b2, r1, r2, t1, t2, l1, l2]`.
    pub(crate) fn display_patch(&self, scale: f64) -> [[f64; 3]; 12] {
        let [c0, c1, c2, c3] = match self.corners {
            DeformedShellCorners::Triangle([a, b, c]) => [a, b, c, c],
            DeformedShellCorners::Quad(corners) => corners,
        };
        let [p0, b1, b2, p1] = edge_display_controls(c0, c1, scale);
        let [_, r1, r2, p2] = edge_display_controls(c1, c2, scale);
        let [p3, t1, t2, _] = edge_display_controls(c3, c2, scale);
        let [_, l1, l2, _] = edge_display_controls(c0, c3, scale);
        [p0, p1, p2, p3, b1, b2, r1, r2, t1, t2, l1, l2]
    }

    /// Extracts the 3 (triangle) or 4 (quad) cubic Bézier edge control arrays from `patch`.
    pub(crate) fn patch_edges(patch: &[[f64; 3]; 12], is_quad: bool) -> ([[[f64; 3]; 4]; 4], usize) {
        let [p0, p1, p2, p3, b1, b2, r1, r2, t1, t2, l1, l2] = *patch;
        let bottom = [p0, b1, b2, p1];
        let right = [p1, r1, r2, p2];
        let left = [p0, l1, l2, p3];
        if is_quad {
            let top = [p3, t1, t2, p2];
            ([bottom, right, top, left], 4)
        } else {
            ([bottom, right, left, [[0.0; 3]; 4]], 3)
        }
    }
}

fn edge_display_controls(a: DeformedCorner, b: DeformedCorner, scale: f64) -> [[f64; 3]; 4] {
    let e = std::array::from_fn(|i| b.position[i] - a.position[i]);
    let len_sq = e[0] * e[0] + e[1] * e[1] + e[2] * e[2];
    let ua = [a.displacement[0], a.displacement[1], a.displacement[2]];
    let ub = [b.displacement[0], b.displacement[1], b.displacement[2]];
    let ra = [a.displacement[3], a.displacement[4], a.displacement[5]];
    let rb = [b.displacement[3], b.displacement[4], b.displacement[5]];

    let delta: [f64; 3] = std::array::from_fn(|i| ub[i] - ua[i]);
    let delta_axial = if len_sq > 0.0 {
        let proj = (delta[0] * e[0] + delta[1] * e[1] + delta[2] * e[2]) / len_sq;
        [e[0] * proj, e[1] * proj, e[2] * proj]
    } else {
        [0.0; 3]
    };
    let cross = |r: [f64; 3], v: [f64; 3]| {
        [
            r[1] * v[2] - r[2] * v[1],
            r[2] * v[0] - r[0] * v[2],
            r[0] * v[1] - r[1] * v[0],
        ]
    };
    let slope_a = cross(ra, e);
    let slope_b = cross(rb, e);

    let c = [
        ua,
        std::array::from_fn(|i| ua[i] + (delta_axial[i] + slope_a[i]) / 3.0),
        std::array::from_fn(|i| ub[i] - (delta_axial[i] + slope_b[i]) / 3.0),
        ub,
    ];
    std::array::from_fn(|k| {
        let t = k as f64 / 3.0;
        std::array::from_fn(|i| (1.0 - t) * a.position[i] + t * b.position[i] + scale * c[k][i])
    })
}
