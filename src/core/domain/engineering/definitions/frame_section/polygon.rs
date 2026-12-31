use super::shapes::{circular, hollow_circular, hollow_rectangular, i_section, rectangular, t_section};
use crate::eng::section::Polygon;
use crate::models::definitions::frame_section::FrameSectionShape;

/// Builds the section outline and any holes.
pub(crate) fn polygon(shape: FrameSectionShape) -> Polygon {
    match shape {
        FrameSectionShape::Rectangular { width, height } => rectangular::polygon(width, height),
        FrameSectionShape::Circular { diameter } => circular::polygon(diameter),
        FrameSectionShape::TSection {
            flange_width,
            height,
            flange_thickness,
            web_thickness,
        } => t_section::polygon(
            flange_width,
            height,
            flange_thickness,
            web_thickness,
        ),
        FrameSectionShape::ISection {
            top_flange_width,
            bottom_flange_width,
            height,
            top_flange_thickness,
            bottom_flange_thickness,
            web_thickness,
        } => i_section::polygon(
            top_flange_width,
            bottom_flange_width,
            height,
            top_flange_thickness,
            bottom_flange_thickness,
            web_thickness,
        ),
        FrameSectionShape::HollowCircular {
            outer_diameter,
            wall_thickness,
        } => hollow_circular::polygon(
            outer_diameter,
            wall_thickness,
        ),
        FrameSectionShape::HollowRectangular {
            width,
            height,
            flange_thickness,
            web_thickness,
        } => hollow_rectangular::polygon(
            width,
            height,
            flange_thickness,
            web_thickness,
        ),
    }
}
