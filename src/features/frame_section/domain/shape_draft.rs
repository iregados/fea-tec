use super::ShapeDraft;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FrameSectionKind {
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

    /// Create blank text fields for this shape.
    pub fn empty_input(self) -> ShapeDraft {
        match self {
            FrameSectionKind::Rectangular => ShapeDraft::Rectangular {
                width: String::new(),
                height: String::new(),
            },
            FrameSectionKind::Circular => ShapeDraft::Circular {
                diameter: String::new(),
            },
            FrameSectionKind::TSection => ShapeDraft::TSection {
                flange_width: String::new(),
                height: String::new(),
                flange_thickness: String::new(),
                web_thickness: String::new(),
            },
            FrameSectionKind::ISection => ShapeDraft::ISection {
                top_flange_width: String::new(),
                bottom_flange_width: String::new(),
                height: String::new(),
                top_flange_thickness: String::new(),
                bottom_flange_thickness: String::new(),
                web_thickness: String::new(),
            },
            FrameSectionKind::HollowCircular => ShapeDraft::HollowCircular {
                outer_diameter: String::new(),
                wall_thickness: String::new(),
            },
            FrameSectionKind::HollowRectangular => ShapeDraft::HollowRectangular {
                width: String::new(),
                height: String::new(),
                flange_thickness: String::new(),
                web_thickness: String::new(),
            },
        }
    }

    /// Identify the shape represented by the dimension fields.
    pub fn from_input(input: &ShapeDraft) -> Self {
        match input {
            ShapeDraft::Rectangular { .. } => Self::Rectangular,
            ShapeDraft::Circular { .. } => Self::Circular,
            ShapeDraft::TSection { .. } => Self::TSection,
            ShapeDraft::ISection { .. } => Self::ISection,
            ShapeDraft::HollowCircular { .. } => Self::HollowCircular,
            ShapeDraft::HollowRectangular { .. } => Self::HollowRectangular,
        }
    }
}

impl std::fmt::Display for FrameSectionKind {
    /// Provide the section type label for the editor.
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
