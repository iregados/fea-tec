use crate::core::util::positive;
use crate::models::definitions::frame_section::FrameSectionShape;

pub(crate) fn validate_frame_section(shape: FrameSectionShape) -> Result<(), &'static str> {
    match shape {
        FrameSectionShape::Rectangular { width, height } => {
            positive(width, "Width must be positive.")?;
            positive(height, "Height must be positive.")
        }
        FrameSectionShape::Circular { diameter } => {
            positive(diameter, "Diameter must be positive.")
        }
        FrameSectionShape::TSection {
            flange_width,
            height,
            flange_thickness,
            web_thickness,
        } => {
            positive(flange_width, "Flange width must be positive.")?;
            positive(height, "Height must be positive.")?;
            positive(flange_thickness, "Flange thickness must be positive.")?;
            positive(web_thickness, "Web thickness must be positive.")?;
            if flange_thickness >= height {
                return Err("Flange thickness must be less than height.");
            }
            if web_thickness >= flange_width {
                return Err("Web thickness must be less than flange width.");
            }
            Ok(())
        }
        FrameSectionShape::ISection {
            top_flange_width,
            bottom_flange_width,
            height,
            top_flange_thickness,
            bottom_flange_thickness,
            web_thickness,
        } => {
            positive(top_flange_width, "Top flange width must be positive.")?;
            positive(bottom_flange_width, "Bottom flange width must be positive.")?;
            positive(height, "Height must be positive.")?;
            positive(top_flange_thickness, "Top flange thickness must be positive.")?;
            positive(bottom_flange_thickness, "Bottom flange thickness must be positive.")?;
            positive(web_thickness, "Web thickness must be positive.")?;
            if top_flange_thickness >= height
                || bottom_flange_thickness >= height - top_flange_thickness
            {
                return Err("Combined flange thickness must be less than height.");
            }
            if web_thickness >= top_flange_width
                || web_thickness >= bottom_flange_width
            {
                return Err("Web thickness must be less than both flange widths.");
            }
            Ok(())
        }
        FrameSectionShape::HollowCircular { outer_diameter, wall_thickness } => {
            positive(outer_diameter, "Outer diameter must be positive.")?;
            positive(wall_thickness, "Wall thickness must be positive.")?;
            if wall_thickness >= outer_diameter * 0.5 {
                return Err("Wall thickness must be less than outer radius.");
            }
            Ok(())
        }
        FrameSectionShape::HollowRectangular {
            width,
            height,
            flange_thickness,
            web_thickness,
        } => {
            positive(width, "Width must be positive.")?;
            positive(height, "Height must be positive.")?;
            positive(flange_thickness, "Flange thickness must be positive.")?;
            positive(web_thickness, "Web thickness must be positive.")?;
            if web_thickness >= width * 0.5 {
                return Err("Web thickness must be less than half the width.");
            }
            if flange_thickness >= height * 0.5 {
                return Err("Flange thickness must be less than half the height.");
            }
            Ok(())
        }
    }
}
