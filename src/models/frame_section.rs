use std::f64::consts::TAU;

use std::sync::Arc;

use futures_signals::signal::{Mutable, ReadOnlyMutable};

use crate::eng::section::{Polygon, SectionError, SectionMesh, SectionProperties};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct FrameSectionId(pub(crate) u64);

// An inscribed 64-gon keeps the relative area deficit below 0.17% before meshing.
const CIRCLE_SEGMENTS: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum FrameSectionShape {
    Rectangular { width_m: f64, height_m: f64 },
    Circular { diameter_m: f64 },
    TSection {
        flange_width_m: f64,
        height_m: f64,
        flange_thickness_m: f64,
        web_thickness_m: f64,
    },
    ISection {
        top_flange_width_m: f64,
        bottom_flange_width_m: f64,
        height_m: f64,
        top_flange_thickness_m: f64,
        bottom_flange_thickness_m: f64,
        web_thickness_m: f64,
    },
    HollowCircular {
        outer_diameter_m: f64,
        wall_thickness_m: f64,
    },
    HollowRectangular {
        width_m: f64,
        height_m: f64,
        flange_thickness_m: f64,
        web_thickness_m: f64,
    },
}

fn circle_ring(radius: f64, ccw: bool) -> Vec<[f64; 2]> {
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

impl FrameSectionShape {
    pub(crate) fn polygon(self) -> Polygon {
        match self {
            Self::Rectangular { width_m, height_m } => {
                let hw = width_m * 0.5;
                let hh = height_m * 0.5;
                Polygon {
                    outer: vec![[-hw, -hh], [hw, -hh], [hw, hh], [-hw, hh]],
                    holes: Vec::new(),
                }
            }
            Self::Circular { diameter_m } => Polygon {
                outer: circle_ring(diameter_m * 0.5, true),
                holes: Vec::new(),
            },
            Self::TSection {
                flange_width_m,
                height_m,
                flange_thickness_m,
                web_thickness_m,
            } => {
                let hbf = flange_width_m * 0.5;
                let hh = height_m * 0.5;
                let htw = web_thickness_m * 0.5;
                let y_flange_bot = hh - flange_thickness_m;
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
            Self::ISection {
                top_flange_width_m,
                bottom_flange_width_m,
                height_m,
                top_flange_thickness_m,
                bottom_flange_thickness_m,
                web_thickness_m,
            } => {
                let htbf = top_flange_width_m * 0.5;
                let hbbf = bottom_flange_width_m * 0.5;
                let hh = height_m * 0.5;
                let htw = web_thickness_m * 0.5;
                let y_bot = -hh + bottom_flange_thickness_m;
                let y_top = hh - top_flange_thickness_m;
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
            Self::HollowCircular {
                outer_diameter_m,
                wall_thickness_m,
            } => {
                let r_out = outer_diameter_m * 0.5;
                let r_in = r_out - wall_thickness_m;
                Polygon {
                    outer: circle_ring(r_out, true),
                    holes: vec![circle_ring(r_in, false)],
                }
            }
            Self::HollowRectangular {
                width_m,
                height_m,
                flange_thickness_m,
                web_thickness_m,
            } => {
                let hw = width_m * 0.5;
                let hh = height_m * 0.5;
                let ihw = hw - web_thickness_m;
                let ihh = hh - flange_thickness_m;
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
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct FrameSection {
    pub(crate) id: FrameSectionId,
    pub(crate) name: String,
    pub(crate) geometry: Arc<EvaluatedFrameSection>,
}

#[derive(Debug)]
pub(crate) struct EvaluatedFrameSection {
    shape: FrameSectionShape,
    polygon: Polygon,
    mesh: SectionMesh,
    properties: SectionProperties,
}

impl EvaluatedFrameSection {
    pub(crate) fn evaluate(shape: FrameSectionShape) -> Result<Arc<Self>, SectionError> {
        let valid = |v: f64| v.is_finite() && v > 0.0;
        match shape {
            FrameSectionShape::Rectangular { width_m, height_m }
                if valid(width_m) && valid(height_m) => {}
            FrameSectionShape::Circular { diameter_m } if valid(diameter_m) => {}
            FrameSectionShape::TSection {
                flange_width_m,
                height_m,
                flange_thickness_m,
                web_thickness_m,
            } if valid(flange_width_m)
                && valid(height_m)
                && valid(flange_thickness_m)
                && valid(web_thickness_m)
                && flange_thickness_m < height_m
                && web_thickness_m < flange_width_m => {}
            FrameSectionShape::ISection {
                top_flange_width_m,
                bottom_flange_width_m,
                height_m,
                top_flange_thickness_m,
                bottom_flange_thickness_m,
                web_thickness_m,
            } if valid(top_flange_width_m)
                && valid(bottom_flange_width_m)
                && valid(height_m)
                && valid(top_flange_thickness_m)
                && valid(bottom_flange_thickness_m)
                && valid(web_thickness_m)
                && top_flange_thickness_m < height_m
                && bottom_flange_thickness_m < height_m - top_flange_thickness_m
                && web_thickness_m < top_flange_width_m
                && web_thickness_m < bottom_flange_width_m => {}
            FrameSectionShape::HollowCircular {
                outer_diameter_m,
                wall_thickness_m,
            } if valid(outer_diameter_m)
                && valid(wall_thickness_m)
                && wall_thickness_m < outer_diameter_m * 0.5 => {}
            FrameSectionShape::HollowRectangular {
                width_m,
                height_m,
                flange_thickness_m,
                web_thickness_m,
            } if valid(width_m)
                && valid(height_m)
                && valid(flange_thickness_m)
                && valid(web_thickness_m)
                && web_thickness_m < width_m * 0.5
                && flange_thickness_m < height_m * 0.5 => {}
            _ => return Err(SectionError::InvalidGeometry),
        }
        let polygon = shape.polygon();
        let (mesh, properties) = crate::eng::section::evaluate(&polygon)?;
        Ok(Arc::new(Self { shape, polygon, mesh, properties }))
    }

    pub(crate) fn shape(&self) -> FrameSectionShape { self.shape }
    pub(crate) fn polygon(&self) -> &Polygon { &self.polygon }
    pub(crate) fn mesh(&self) -> &SectionMesh { &self.mesh }
    pub(crate) fn properties(&self) -> &SectionProperties { &self.properties }
}

#[derive(Default)]
pub(crate) struct FrameSections(Mutable<Vec<FrameSection>>);

impl FrameSections {
    pub(crate) fn items(&self) -> ReadOnlyMutable<Vec<FrameSection>> {
        self.0.read_only()
    }

    pub(crate) fn replace(&self, items: Vec<FrameSection>) {
        self.0.set(items);
    }
}
