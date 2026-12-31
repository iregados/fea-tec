use crate::eng::section::Polygon;

pub(in super::super) fn polygon(
    top_flange_width: f64,
    bottom_flange_width: f64,
    height: f64,
    top_flange_thickness: f64,
    bottom_flange_thickness: f64,
    web_thickness: f64,
) -> Polygon {
    let htbf = top_flange_width * 0.5;
    let hbbf = bottom_flange_width * 0.5;
    let hh = height * 0.5;
    let htw = web_thickness * 0.5;
    let y_bot = -hh + bottom_flange_thickness;
    let y_top = hh - top_flange_thickness;
    Polygon {
        outer: vec![
            [-hbbf, -hh],
            [hbbf, -hh],
            [hbbf, y_bot],
            [htw, y_bot],
            [htw, y_top],
            [htbf, y_top],
            [htbf, hh],
            [-htbf, hh],
            [-htbf, y_top],
            [-htw, y_top],
            [-htw, y_bot],
            [-hbbf, y_bot],
        ],
        holes: Vec::new(),
    }
}
