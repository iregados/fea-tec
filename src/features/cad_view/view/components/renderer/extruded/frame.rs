use std::ops::Range;

use crate::models::definitions::frame_section::{FrameSection, FrameSectionId};

pub(super) type TemplateGeometry = (Vec<[f32; 6]>, Vec<(FrameSectionId, Range<u32>)>);

pub(super) fn build_template_vertices(sections: &crate::models::utils::EntityStore<FrameSectionId, FrameSection>) -> TemplateGeometry {
    let mut vertices: Vec<[f32; 6]> = Vec::new();
    let mut ranges = Vec::new();

    for section in sections.values() {
        let polygon = section.geometry.polygon();
        let mesh = section.geometry.mesh();
        let [c2, c3] = section.geometry.properties().centroid;
        let start = vertices.len() as u32;

        let mut emit_ring = |ring: &[[f64; 2]], expect_ccw: bool| {
            if ring.len() < 3 {
                return;
            }
            let is_ccw = signed_area(ring) >= 0.0;
            let n = ring.len();
            for i in 0..n {
                let (p0, p1) = if is_ccw == expect_ccw {
                    (ring[i], ring[(i + 1) % n])
                } else {
                    (ring[(i + 1) % n], ring[i])
                };
                let du = p1[0] - p0[0];
                let dv = p1[1] - p0[1];
                let len = du.hypot(dv);
                if len == 0.0 {
                    continue;
                }
                let n2 = (dv / len) as f32;
                let n3 = (-du / len) as f32;
                let u0 = (p0[0] - c2) as f32;
                let v0 = (p0[1] - c3) as f32;
                let u1 = (p1[0] - c2) as f32;
                let v1 = (p1[1] - c3) as f32;
                vertices.push([0.0, u0, v0, 0.0, n2, n3]);
                vertices.push([0.0, u1, v1, 0.0, n2, n3]);
                vertices.push([1.0, u1, v1, 0.0, n2, n3]);
                vertices.push([0.0, u0, v0, 0.0, n2, n3]);
                vertices.push([1.0, u1, v1, 0.0, n2, n3]);
                vertices.push([1.0, u0, v0, 0.0, n2, n3]);
            }
        };

        emit_ring(&polygon.outer, true);
        for hole in &polygon.holes {
            emit_ring(hole, false);
        }

        let mut emit_cap_tri = |p0: [f64; 2], mut p1: [f64; 2], mut p2: [f64; 2]| {
            if (p1[0] - p0[0]) * (p2[1] - p0[1]) - (p1[1] - p0[1]) * (p2[0] - p0[0]) < 0.0 {
                std::mem::swap(&mut p1, &mut p2);
            }
            let u0 = (p0[0] - c2) as f32;
            let v0 = (p0[1] - c3) as f32;
            let u1 = (p1[0] - c2) as f32;
            let v1 = (p1[1] - c3) as f32;
            let u2 = (p2[0] - c2) as f32;
            let v2 = (p2[1] - c3) as f32;
            vertices.push([1.0, u0, v0, 1.0, 0.0, 0.0]);
            vertices.push([1.0, u1, v1, 1.0, 0.0, 0.0]);
            vertices.push([1.0, u2, v2, 1.0, 0.0, 0.0]);
            vertices.push([0.0, u0, v0, -1.0, 0.0, 0.0]);
            vertices.push([0.0, u2, v2, -1.0, 0.0, 0.0]);
            vertices.push([0.0, u1, v1, -1.0, 0.0, 0.0]);
        };

        if polygon.holes.is_empty() && is_convex(&polygon.outer) {
            let outer = &polygon.outer;
            let p0 = outer[0];
            for i in 1..outer.len().saturating_sub(1) {
                emit_cap_tri(p0, outer[i], outer[i + 1]);
            }
        } else {
            for &[i0, i1, i2] in &mesh.triangles {
                emit_cap_tri(
                    mesh.vertices[i0],
                    mesh.vertices[i1],
                    mesh.vertices[i2],
                );
            }
        }

        let end = vertices.len() as u32;
        if end > start {
            ranges.push((section.id, start..end));
        }
    }

    (vertices, ranges)
}

fn signed_area(ring: &[[f64; 2]]) -> f64 {
    let n = ring.len();
    (0..n)
        .map(|i| {
            let p0 = ring[i];
            let p1 = ring[(i + 1) % n];
            p0[0] * p1[1] - p1[0] * p0[1]
        })
        .sum::<f64>()
        * 0.5
}

fn is_convex(ring: &[[f64; 2]]) -> bool {
    let n = ring.len();
    if n < 3 {
        return false;
    }
    let mut sign = 0.0_f64;
    for i in 0..n {
        let a = ring[i];
        let b = ring[(i + 1) % n];
        let c = ring[(i + 2) % n];
        let cross = (b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0]);
        if cross != 0.0 {
            if sign == 0.0 {
                sign = cross;
            } else if sign * cross < 0.0 {
                return false;
            }
        }
    }
    sign != 0.0
}
