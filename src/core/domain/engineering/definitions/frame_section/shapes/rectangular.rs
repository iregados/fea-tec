use crate::eng::section::Polygon;

pub(in super::super) fn polygon(width: f64, height: f64) -> Polygon {
    let hw = width * 0.5;
    let hh = height * 0.5;
    Polygon {
        outer: vec![[-hw, -hh], [hw, -hh], [hw, hh], [-hw, hh]],
        holes: Vec::new(),
    }
}
