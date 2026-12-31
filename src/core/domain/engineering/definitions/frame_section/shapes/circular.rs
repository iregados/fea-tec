use std::f64::consts::TAU;

use crate::eng::section::Polygon;

// An inscribed 64-gon keeps the relative area deficit below 0.17% before meshing.
const CIRCLE_SEGMENTS: usize = 64;

/// Approximates a circle with a ring of vertices.
pub(super) fn circle_ring(radius: f64, ccw: bool) -> Vec<[f64; 2]> {
    let points = (0..CIRCLE_SEGMENTS).map(|i| {
        let angle = TAU * (i as f64) / (CIRCLE_SEGMENTS as f64);
        [radius * angle.cos(), radius * angle.sin()]
    });
    if ccw {
        points.collect()
    } else {
        points.rev().collect()
    }
}

pub(in super::super) fn polygon(diameter: f64) -> Polygon {
    Polygon {
        outer: circle_ring(diameter * 0.5, true),
        holes: Vec::new(),
    }
}
