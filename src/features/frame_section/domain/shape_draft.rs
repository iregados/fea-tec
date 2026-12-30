use crate::models::frame_section::FrameSectionShape;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::features::frame_section) enum FrameSectionKind {
    Rectangular,
    Circular,
    TSection,
    ISection,
    HollowCircular,
    HollowRectangular,
}

impl FrameSectionKind {
    pub const ALL: [Self; 6] = [
        Self::Rectangular,
        Self::Circular,
        Self::TSection,
        Self::ISection,
        Self::HollowCircular,
        Self::HollowRectangular,
    ];
}

impl std::fmt::Display for FrameSectionKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Rectangular => "Rectangular",
            Self::Circular => "Circular",
            Self::TSection => "T section",
            Self::ISection => "I section",
            Self::HollowCircular => "Hollow circular",
            Self::HollowRectangular => "Hollow rectangular",
        })
    }
}

pub(in crate::features::frame_section) enum ShapeDraft {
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

impl ShapeDraft {
    pub fn new(kind: FrameSectionKind) -> Self {
        match kind {
            FrameSectionKind::Rectangular => Self::Rectangular {
                width: String::new(),
                height: String::new(),
            },
            FrameSectionKind::Circular => Self::Circular {
                diameter: String::new(),
            },
            FrameSectionKind::TSection => Self::TSection {
                flange_width: String::new(),
                height: String::new(),
                flange_thickness: String::new(),
                web_thickness: String::new(),
            },
            FrameSectionKind::ISection => Self::ISection {
                top_flange_width: String::new(),
                bottom_flange_width: String::new(),
                height: String::new(),
                top_flange_thickness: String::new(),
                bottom_flange_thickness: String::new(),
                web_thickness: String::new(),
            },
            FrameSectionKind::HollowCircular => Self::HollowCircular {
                outer_diameter: String::new(),
                wall_thickness: String::new(),
            },
            FrameSectionKind::HollowRectangular => Self::HollowRectangular {
                width: String::new(),
                height: String::new(),
                flange_thickness: String::new(),
                web_thickness: String::new(),
            },
        }
    }

    pub fn from_shape(shape: FrameSectionShape) -> Self {
        match shape {
            FrameSectionShape::Rectangular { width_m, height_m } => Self::Rectangular {
                width: width_m.to_string(),
                height: height_m.to_string(),
            },
            FrameSectionShape::Circular { diameter_m } => Self::Circular {
                diameter: diameter_m.to_string(),
            },
            FrameSectionShape::TSection {
                flange_width_m,
                height_m,
                flange_thickness_m,
                web_thickness_m,
            } => Self::TSection {
                flange_width: flange_width_m.to_string(),
                height: height_m.to_string(),
                flange_thickness: flange_thickness_m.to_string(),
                web_thickness: web_thickness_m.to_string(),
            },
            FrameSectionShape::ISection {
                top_flange_width_m,
                bottom_flange_width_m,
                height_m,
                top_flange_thickness_m,
                bottom_flange_thickness_m,
                web_thickness_m,
            } => Self::ISection {
                top_flange_width: top_flange_width_m.to_string(),
                bottom_flange_width: bottom_flange_width_m.to_string(),
                height: height_m.to_string(),
                top_flange_thickness: top_flange_thickness_m.to_string(),
                bottom_flange_thickness: bottom_flange_thickness_m.to_string(),
                web_thickness: web_thickness_m.to_string(),
            },
            FrameSectionShape::HollowCircular {
                outer_diameter_m,
                wall_thickness_m,
            } => Self::HollowCircular {
                outer_diameter: outer_diameter_m.to_string(),
                wall_thickness: wall_thickness_m.to_string(),
            },
            FrameSectionShape::HollowRectangular {
                width_m,
                height_m,
                flange_thickness_m,
                web_thickness_m,
            } => Self::HollowRectangular {
                width: width_m.to_string(),
                height: height_m.to_string(),
                flange_thickness: flange_thickness_m.to_string(),
                web_thickness: web_thickness_m.to_string(),
            },
        }
    }

    pub fn kind(&self) -> FrameSectionKind {
        match self {
            Self::Rectangular { .. } => FrameSectionKind::Rectangular,
            Self::Circular { .. } => FrameSectionKind::Circular,
            Self::TSection { .. } => FrameSectionKind::TSection,
            Self::ISection { .. } => FrameSectionKind::ISection,
            Self::HollowCircular { .. } => FrameSectionKind::HollowCircular,
            Self::HollowRectangular { .. } => FrameSectionKind::HollowRectangular,
        }
    }

    pub fn parse(&self) -> Result<FrameSectionShape, &'static str> {
        match self {
            Self::Rectangular { width, height } => {
                if width.trim().is_empty() || height.trim().is_empty() {
                    return Err("Fill in all section dimensions.");
                }
                let width_m = parse_positive(width, "Width must be positive.")?;
                let height_m = parse_positive(height, "Height must be positive.")?;
                Ok(FrameSectionShape::Rectangular { width_m, height_m })
            }
            Self::Circular { diameter } => {
                if diameter.trim().is_empty() {
                    return Err("Fill in all section dimensions.");
                }
                let diameter_m = parse_positive(diameter, "Diameter must be positive.")?;
                Ok(FrameSectionShape::Circular { diameter_m })
            }
            Self::TSection {
                flange_width,
                height,
                flange_thickness,
                web_thickness,
            } => {
                if flange_width.trim().is_empty()
                    || height.trim().is_empty()
                    || flange_thickness.trim().is_empty()
                    || web_thickness.trim().is_empty()
                {
                    return Err("Fill in all section dimensions.");
                }
                let flange_width_m =
                    parse_positive(flange_width, "Flange width must be positive.")?;
                let height_m = parse_positive(height, "Height must be positive.")?;
                let flange_thickness_m =
                    parse_positive(flange_thickness, "Flange thickness must be positive.")?;
                let web_thickness_m =
                    parse_positive(web_thickness, "Web thickness must be positive.")?;
                if flange_thickness_m >= height_m {
                    return Err("Flange thickness must be less than height.");
                }
                if web_thickness_m >= flange_width_m {
                    return Err("Web thickness must be less than flange width.");
                }
                Ok(FrameSectionShape::TSection {
                    flange_width_m,
                    height_m,
                    flange_thickness_m,
                    web_thickness_m,
                })
            }
            Self::ISection {
                top_flange_width,
                bottom_flange_width,
                height,
                top_flange_thickness,
                bottom_flange_thickness,
                web_thickness,
            } => {
                if top_flange_width.trim().is_empty()
                    || bottom_flange_width.trim().is_empty()
                    || height.trim().is_empty()
                    || top_flange_thickness.trim().is_empty()
                    || bottom_flange_thickness.trim().is_empty()
                    || web_thickness.trim().is_empty()
                {
                    return Err("Fill in all section dimensions.");
                }
                let top_flange_width_m =
                    parse_positive(top_flange_width, "Top flange width must be positive.")?;
                let bottom_flange_width_m =
                    parse_positive(bottom_flange_width, "Bottom flange width must be positive.")?;
                let height_m = parse_positive(height, "Height must be positive.")?;
                let top_flange_thickness_m = parse_positive(
                    top_flange_thickness,
                    "Top flange thickness must be positive.",
                )?;
                let bottom_flange_thickness_m = parse_positive(
                    bottom_flange_thickness,
                    "Bottom flange thickness must be positive.",
                )?;
                let web_thickness_m =
                    parse_positive(web_thickness, "Web thickness must be positive.")?;
                if top_flange_thickness_m >= height_m
                    || bottom_flange_thickness_m >= height_m - top_flange_thickness_m
                {
                    return Err("Combined flange thickness must be less than height.");
                }
                if web_thickness_m >= top_flange_width_m
                    || web_thickness_m >= bottom_flange_width_m
                {
                    return Err("Web thickness must be less than both flange widths.");
                }
                Ok(FrameSectionShape::ISection {
                    top_flange_width_m,
                    bottom_flange_width_m,
                    height_m,
                    top_flange_thickness_m,
                    bottom_flange_thickness_m,
                    web_thickness_m,
                })
            }
            Self::HollowCircular {
                outer_diameter,
                wall_thickness,
            } => {
                if outer_diameter.trim().is_empty() || wall_thickness.trim().is_empty() {
                    return Err("Fill in all section dimensions.");
                }
                let outer_diameter_m =
                    parse_positive(outer_diameter, "Outer diameter must be positive.")?;
                let wall_thickness_m =
                    parse_positive(wall_thickness, "Wall thickness must be positive.")?;
                if wall_thickness_m >= outer_diameter_m * 0.5 {
                    return Err("Wall thickness must be less than outer radius.");
                }
                Ok(FrameSectionShape::HollowCircular {
                    outer_diameter_m,
                    wall_thickness_m,
                })
            }
            Self::HollowRectangular {
                width,
                height,
                flange_thickness,
                web_thickness,
            } => {
                if width.trim().is_empty()
                    || height.trim().is_empty()
                    || flange_thickness.trim().is_empty()
                    || web_thickness.trim().is_empty()
                {
                    return Err("Fill in all section dimensions.");
                }
                let width_m = parse_positive(width, "Width must be positive.")?;
                let height_m = parse_positive(height, "Height must be positive.")?;
                let flange_thickness_m =
                    parse_positive(flange_thickness, "Flange thickness must be positive.")?;
                let web_thickness_m =
                    parse_positive(web_thickness, "Web thickness must be positive.")?;
                if web_thickness_m >= width_m * 0.5 {
                    return Err("Web thickness must be less than half the width.");
                }
                if flange_thickness_m >= height_m * 0.5 {
                    return Err("Flange thickness must be less than half the height.");
                }
                Ok(FrameSectionShape::HollowRectangular {
                    width_m,
                    height_m,
                    flange_thickness_m,
                    web_thickness_m,
                })
            }
        }
    }
}

fn parse_positive(field: &str, message: &'static str) -> Result<f64, &'static str> {
    field
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite() && *v > 0.0)
        .ok_or(message)
}
