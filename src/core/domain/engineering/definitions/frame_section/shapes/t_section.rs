use crate::eng::section::Polygon;

pub(in super::super) fn polygon(
    flange_width: f64,
    height: f64,
    flange_thickness: f64,
    web_thickness: f64,
) -> Polygon {
    let hbf = flange_width * 0.5;
    let hh = height * 0.5;
    let htw = web_thickness * 0.5;
    let y_flange_bot = hh - flange_thickness;
    Polygon {
        outer: vec![
            [-htw, -hh],
            [htw, -hh],
            [htw, y_flange_bot],
            [hbf, y_flange_bot],
            [hbf, hh],
            [-hbf, hh],
            [-hbf, y_flange_bot],
            [-htw, y_flange_bot],
        ],
        holes: Vec::new(),
    }
}
