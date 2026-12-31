use crate::models::definitions::frame_section::FrameSectionShape;

/// Text dimensions for a single frame section shape.
pub(crate) enum FrameSectionInput {
    Rectangular {
        width: String,
        height: String,
    },
    Circular {
        diameter: String,
    },
    TSection {
        flange_width: String,
        height: String,
        flange_thickness: String,
        web_thickness: String,
    },
    ISection {
        top_flange_width: String,
        bottom_flange_width: String,
        height: String,
        top_flange_thickness: String,
        bottom_flange_thickness: String,
        web_thickness: String,
    },
    HollowCircular {
        outer_diameter: String,
        wall_thickness: String,
    },
    HollowRectangular {
        width: String,
        height: String,
        flange_thickness: String,
        web_thickness: String,
    },
}

impl From<FrameSectionShape> for FrameSectionInput {
    fn from(shape: FrameSectionShape) -> Self {
        match shape {
            FrameSectionShape::Rectangular { width, height } => Self::Rectangular {
                width: width.to_string(),
                height: height.to_string(),
            },
            FrameSectionShape::Circular { diameter } => Self::Circular {
                diameter: diameter.to_string(),
            },
            FrameSectionShape::TSection {
                flange_width,
                height,
                flange_thickness,
                web_thickness,
            } => Self::TSection {
                flange_width: flange_width.to_string(),
                height: height.to_string(),
                flange_thickness: flange_thickness.to_string(),
                web_thickness: web_thickness.to_string(),
            },
            FrameSectionShape::ISection {
                top_flange_width,
                bottom_flange_width,
                height,
                top_flange_thickness,
                bottom_flange_thickness,
                web_thickness,
            } => Self::ISection {
                top_flange_width: top_flange_width.to_string(),
                bottom_flange_width: bottom_flange_width.to_string(),
                height: height.to_string(),
                top_flange_thickness: top_flange_thickness.to_string(),
                bottom_flange_thickness: bottom_flange_thickness.to_string(),
                web_thickness: web_thickness.to_string(),
            },
            FrameSectionShape::HollowCircular {
                outer_diameter,
                wall_thickness,
            } => Self::HollowCircular {
                outer_diameter: outer_diameter.to_string(),
                wall_thickness: wall_thickness.to_string(),
            },
            FrameSectionShape::HollowRectangular {
                width,
                height,
                flange_thickness,
                web_thickness,
            } => Self::HollowRectangular {
                width: width.to_string(),
                height: height.to_string(),
                flange_thickness: flange_thickness.to_string(),
                web_thickness: web_thickness.to_string(),
            },
        }
    }
}
