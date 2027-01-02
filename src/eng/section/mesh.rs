use std::fmt;

use spade::handles::FixedVertexHandle;
use spade::{AngleLimit, ConstrainedDelaunayTriangulation, Point2, RefinementParameters, Triangulation};

use crate::core::util::is_positive;

// Near-zero area makes centroid, radius of gyration, and FEM Jacobian division unstable.
pub(super) const AREA_EPS: f64 = 1e-12;

/// Closed 2D polygon in consistent length units `L`.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Polygon {
    pub(crate) outer: Vec<[f64; 2]>,
    pub(crate) holes: Vec<Vec<[f64; 2]>>,
}

/// Triangulated 2D section mesh in consistent length units `L`.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SectionMesh {
    pub(crate) vertices: Vec<[f64; 2]>,
    pub(crate) triangles: Vec<[usize; 3]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SectionError {
    TooFewVertices,
    NonFiniteCoordinate,
    InvalidGeometry,
    DegenerateArea,
    SolverFailed,
}

impl fmt::Display for SectionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooFewVertices => f.write_str("Polygon rings require at least 3 vertices."),
            Self::NonFiniteCoordinate => f.write_str("Polygon coordinates must be finite."),
            Self::InvalidGeometry => f.write_str("Polygon geometry or mesh parameters are invalid."),
            Self::DegenerateArea => f.write_str("Polygon area is zero or degenerate."),
            Self::SolverFailed => f.write_str("Sparse linear solver failed."),
        }
    }
}

impl std::error::Error for SectionError {}

pub(super) fn triangle_area(p0: [f64; 2], p1: [f64; 2], p2: [f64; 2]) -> f64 {
    0.5 * ((p1[0] - p0[0]) * (p2[1] - p0[1]) - (p2[0] - p0[0]) * (p1[1] - p0[1])).abs()
}

/// Generates a refined Constrained Delaunay mesh for a 2D polygon with optional holes.
pub(super) fn generate(
    polygon: &Polygon,
    max_element_area: Option<f64>,
) -> Result<SectionMesh, SectionError> {
    if polygon.outer.len() < 3 || polygon.holes.iter().any(|hole| hole.len() < 3) {
        return Err(SectionError::TooFewVertices);
    }

    let mut min_2 = f64::INFINITY;
    let mut max_2 = f64::NEG_INFINITY;
    let mut min_3 = f64::INFINITY;
    let mut max_3 = f64::NEG_INFINITY;
    for &pt in &polygon.outer {
        if !pt[0].is_finite() || !pt[1].is_finite() {
            return Err(SectionError::NonFiniteCoordinate);
        }
        min_2 = min_2.min(pt[0]);
        max_2 = max_2.max(pt[0]);
        min_3 = min_3.min(pt[1]);
        max_3 = max_3.max(pt[1]);
    }
    for hole in &polygon.holes {
        for &pt in hole {
            if !pt[0].is_finite() || !pt[1].is_finite() {
                return Err(SectionError::NonFiniteCoordinate);
            }
        }
    }

    let bbox_area = (max_2 - min_2) * (max_3 - min_3);
    if !bbox_area.is_finite() || bbox_area <= AREA_EPS {
        return Err(SectionError::DegenerateArea);
    }

    let target_max_area = max_element_area.unwrap_or(bbox_area / 800.0);
    if !is_positive(target_max_area) {
        return Err(SectionError::InvalidGeometry);
    }

    let lattice_area = 0.7 * target_max_area;
    let target_edge = (4.0 * lattice_area / 3.0_f64.sqrt()).sqrt();

    let mut cdt = ConstrainedDelaunayTriangulation::<Point2<f64>>::new();
    let outer_ring = subdivide_ring(&polygon.outer, target_edge)?;
    insert_ring(&mut cdt, &outer_ring)?;
    for hole in &polygon.holes {
        let hole_ring = subdivide_ring(hole, target_edge)?;
        insert_ring(&mut cdt, &hole_ring)?;
    }

    seed_interior_lattice(
        &mut cdt,
        &polygon.outer,
        &polygon.holes,
        [min_2, max_2, min_3, max_3],
        target_edge,
    )?;

    let params = RefinementParameters::<f64>::new()
        .exclude_outer_faces(true)
        .with_angle_limit(AngleLimit::from_deg(25.0))
        .with_max_allowed_area(target_max_area);
    cdt.refine(params);

    let mut vertex_map = vec![usize::MAX; cdt.num_vertices()];
    let mut vertices = Vec::with_capacity(cdt.num_vertices());
    let mut triangles = Vec::with_capacity(cdt.num_inner_faces());

    for face in cdt.inner_faces() {
        let [v0, v1, v2] = face.vertices();
        let p0 = v0.position();
        let p1 = v1.position();
        let p2 = v2.position();
        let centroid = [(p0.x + p1.x + p2.x) / 3.0, (p0.y + p1.y + p2.y) / 3.0];
        if !is_inside_section(centroid, &polygon.outer, &polygon.holes) {
            continue;
        }
        let i0 = map_vertex(v0.fix(), p0, &mut vertex_map, &mut vertices);
        let i1 = map_vertex(v1.fix(), p1, &mut vertex_map, &mut vertices);
        let i2 = map_vertex(v2.fix(), p2, &mut vertex_map, &mut vertices);
        triangles.push([i0, i1, i2]);
    }

    if triangles.is_empty() {
        return Err(SectionError::DegenerateArea);
    }

    Ok(SectionMesh { vertices, triangles })
}

fn subdivide_ring(ring: &[[f64; 2]], target_edge: f64) -> Result<Vec<[f64; 2]>, SectionError> {
    let mut handles = Vec::with_capacity(ring.len());
    for &pt in ring {
        if handles.last().is_some_and(|&prev| prev == pt) {
            continue;
        }
        handles.push(pt);
    }
    if handles.len() > 1 && handles.first() == handles.last() {
        handles.pop();
    }
    if handles.len() < 3 {
        return Err(SectionError::TooFewVertices);
    }

    let mut subdivided = Vec::with_capacity(handles.len());
    for i in 0..handles.len() {
        let a = handles[i];
        let b = handles[(i + 1) % handles.len()];
        let len = (b[0] - a[0]).hypot(b[1] - a[1]);
        let segments = (len / target_edge).round().max(1.0) as usize;
        subdivided.push(a);
        for s in 1..segments {
            let t = s as f64 / segments as f64;
            subdivided.push([a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])]);
        }
    }
    Ok(subdivided)
}

fn insert_ring(
    cdt: &mut ConstrainedDelaunayTriangulation<Point2<f64>>,
    ring: &[[f64; 2]],
) -> Result<(), SectionError> {
    let mut handles = Vec::with_capacity(ring.len());
    for &[x, y] in ring {
        let handle = cdt
            .insert(Point2::new(x, y))
            .map_err(|_| SectionError::InvalidGeometry)?;
        handles.push(handle);
    }
    for i in 0..handles.len() {
        let a = handles[i];
        let b = handles[(i + 1) % handles.len()];
        if a == b {
            continue;
        }
        if !cdt.can_add_constraint(a, b) {
            return Err(SectionError::InvalidGeometry);
        }
        cdt.add_constraint(a, b);
    }
    Ok(())
}

fn seed_interior_lattice(
    cdt: &mut ConstrainedDelaunayTriangulation<Point2<f64>>,
    outer: &[[f64; 2]],
    holes: &[Vec<[f64; 2]>],
    bounds: [f64; 4],
    target_edge: f64,
) -> Result<(), SectionError> {
    let [min_2, max_2, min_3, max_3] = bounds;
    let c2 = 0.5 * (min_2 + max_2);
    let c3 = 0.5 * (min_3 + max_3);
    let d2 = target_edge;
    let d3 = target_edge * 0.5 * 3.0_f64.sqrt();
    let min_dist_sq = (0.5 * target_edge).powi(2);

    let n2 = ((max_2 - min_2) / (2.0 * d2)).ceil() as isize;
    let n3 = ((max_3 - min_3) / (2.0 * d3)).ceil() as isize;

    for j in -n3..=n3 {
        let coord3 = c3 + j as f64 * d3;
        let offset2 = if j.rem_euclid(2) == 1 { 0.5 * d2 } else { 0.0 };
        for i in -n2..=n2 {
            let coord2 = c2 + i as f64 * d2 + offset2;
            let pt = [coord2, coord3];
            if !is_inside_section(pt, outer, holes) {
                continue;
            }
            if min_dist_sq_to_ring(pt, outer) < min_dist_sq
                || holes.iter().any(|hole| min_dist_sq_to_ring(pt, hole) < min_dist_sq)
            {
                continue;
            }
            cdt.insert(Point2::new(coord2, coord3))
                .map_err(|_| SectionError::InvalidGeometry)?;
        }
    }
    Ok(())
}

fn is_inside_section(pt: [f64; 2], outer: &[[f64; 2]], holes: &[Vec<[f64; 2]>]) -> bool {
    point_in_ring(pt, outer) && !holes.iter().any(|hole| point_in_ring(pt, hole))
}

fn point_in_ring(pt: [f64; 2], ring: &[[f64; 2]]) -> bool {
    let mut inside = false;
    let mut j = ring.len() - 1;
    for i in 0..ring.len() {
        let [xi, yi] = ring[i];
        let [xj, yj] = ring[j];
        let intersects = ((yi > pt[1]) != (yj > pt[1]))
            && (pt[0] < (xj - xi) * (pt[1] - yi) / (yj - yi) + xi);
        if intersects {
            inside = !inside;
        }
        j = i;
    }
    inside
}

fn min_dist_sq_to_ring(pt: [f64; 2], ring: &[[f64; 2]]) -> f64 {
    let mut min_sq = f64::INFINITY;
    for i in 0..ring.len() {
        let a = ring[i];
        let b = ring[(i + 1) % ring.len()];
        let ab2 = b[0] - a[0];
        let ab3 = b[1] - a[1];
        let len_sq = ab2 * ab2 + ab3 * ab3;
        let t = if len_sq > 0.0 {
            (((pt[0] - a[0]) * ab2 + (pt[1] - a[1]) * ab3) / len_sq).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let p2 = a[0] + t * ab2;
        let p3 = a[1] + t * ab3;
        let dist_sq = (pt[0] - p2).powi(2) + (pt[1] - p3).powi(2);
        min_sq = min_sq.min(dist_sq);
    }
    min_sq
}

fn map_vertex(
    handle: FixedVertexHandle,
    pos: Point2<f64>,
    vertex_map: &mut [usize],
    vertices: &mut Vec<[f64; 2]>,
) -> usize {
    let slot = &mut vertex_map[handle.index()];
    if *slot == usize::MAX {
        *slot = vertices.len();
        vertices.push([pos.x, pos.y]);
    }
    *slot
}
