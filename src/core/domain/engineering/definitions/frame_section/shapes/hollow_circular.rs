use crate::eng::section::Polygon;
use super::circular::circle_ring;

pub(in super::super) fn polygon(outer_diameter: f64, wall_thickness: f64) -> Polygon {
    let r_out = outer_diameter * 0.5;
    let r_in = r_out - wall_thickness;
    Polygon {
        outer: circle_ring(r_out, true),
        holes: vec![circle_ring(r_in, false)],
    }
}
