use std::sync::Arc;

use crate::eng::section::{Polygon, SectionMesh, SectionProperties};
pub(crate) use crate::models::utils::FrameSectionId;

/// Cross-section dimensions in metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum FrameSectionShape {
    Rectangular { width: f64, height: f64 },
    Circular { diameter: f64 },
    TSection {
        flange_width: f64,
        height: f64,
        flange_thickness: f64,
        web_thickness: f64,
    },
    ISection {
        top_flange_width: f64,
        bottom_flange_width: f64,
        height: f64,
        top_flange_thickness: f64,
        bottom_flange_thickness: f64,
        web_thickness: f64,
    },
    HollowCircular {
        outer_diameter: f64,
        wall_thickness: f64,
    },
    HollowRectangular {
        width: f64,
        height: f64,
        flange_thickness: f64,
        web_thickness: f64,
    },
}

/// Named frame section with shared evaluated geometry.
#[derive(Clone, Debug)]
pub(crate) struct FrameSection {
    pub(crate) id: FrameSectionId,
    pub(crate) name: String,
    pub(crate) geometry: Arc<EvaluatedFrameSection>,
}

impl PartialEq for FrameSection {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
            && self.name == other.name
            && self.geometry.shape() == other.geometry.shape()
    }
}

/// Section outline, mesh and calculated properties for one shape.
#[derive(Debug)]
pub(crate) struct EvaluatedFrameSection {
    pub(crate) shape: FrameSectionShape,
    pub(crate) polygon: Polygon,
    pub(crate) mesh: SectionMesh,
    pub(crate) properties: SectionProperties,
}

impl EvaluatedFrameSection {
    pub(crate) fn shape(&self) -> FrameSectionShape { self.shape }
    pub(crate) fn polygon(&self) -> &Polygon { &self.polygon }
    pub(crate) fn mesh(&self) -> &SectionMesh { &self.mesh }
    pub(crate) fn properties(&self) -> &SectionProperties { &self.properties }
}
