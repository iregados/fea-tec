use crate::eng::section::Polygon;

pub(in super::super) fn polygon(
    width: f64,
    height: f64,
    flange_thickness: f64,
    web_thickness: f64,
) -> Polygon {
    let hw = width * 0.5;
    let hh = height * 0.5;
    let ihw = hw - web_thickness;
    let ihh = hh - flange_thickness;
    Polygon {
        outer: vec![[-hw, -hh], [hw, -hh], [hw, hh], [-hw, hh]],
        holes: vec![vec![
            [-ihw, -ihh],
            [-ihw, ihh],
            [ihw, ihh],
            [ihw, -ihh],
        ]],
    }
}
