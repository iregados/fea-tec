use crate::core::domain::validation::util::validate_frame_section;
pub(crate) use super::frame_section_input::FrameSectionInput;
use crate::models::definitions::frame_section::FrameSectionShape;

/// Trims the name on save so previews can run while the name is blank.
pub(crate) fn parse_frame_section_name(name: &str) -> Result<String, &'static str> {
    let name = name.trim();
    if name.is_empty() {
        return Err("Enter a section name.");
    }
    Ok(name.to_owned())
}

fn dimension(field: &str, message: &'static str) -> Result<f64, &'static str> {
    let field = field.trim();
    if field.is_empty() {
        return Err("Fill in all section dimensions.");
    }
    field.parse().map_err(|_| message)
}

/// Parses dimensions for both the preview and the saved section.
pub(crate) fn parse_frame_section(
    input: &FrameSectionInput,
) -> Result<FrameSectionShape, &'static str> {
    let shape = match input {
        FrameSectionInput::Rectangular { width, height } => FrameSectionShape::Rectangular {
            width: dimension(width, "Width must be positive.")?,
            height: dimension(height, "Height must be positive.")?,
        },
        FrameSectionInput::Circular { diameter } => FrameSectionShape::Circular {
            diameter: dimension(diameter, "Diameter must be positive.")?,
        },
        FrameSectionInput::TSection {
            flange_width,
            height,
            flange_thickness,
            web_thickness,
        } => FrameSectionShape::TSection {
            flange_width: dimension(flange_width, "Flange width must be positive.")?,
            height: dimension(height, "Height must be positive.")?,
            flange_thickness: dimension(flange_thickness, "Flange thickness must be positive.")?,
            web_thickness: dimension(web_thickness, "Web thickness must be positive.")?,
        },
        FrameSectionInput::ISection {
            top_flange_width,
            bottom_flange_width,
            height,
            top_flange_thickness,
            bottom_flange_thickness,
            web_thickness,
        } => FrameSectionShape::ISection {
            top_flange_width: dimension(top_flange_width, "Top flange width must be positive.")?,
            bottom_flange_width: dimension(
                bottom_flange_width,
                "Bottom flange width must be positive.",
            )?,
            height: dimension(height, "Height must be positive.")?,
            top_flange_thickness: dimension(
                top_flange_thickness,
                "Top flange thickness must be positive.",
            )?,
            bottom_flange_thickness: dimension(
                bottom_flange_thickness,
                "Bottom flange thickness must be positive.",
            )?,
            web_thickness: dimension(web_thickness, "Web thickness must be positive.")?,
        },
        FrameSectionInput::HollowCircular { outer_diameter, wall_thickness } => FrameSectionShape::HollowCircular {
            outer_diameter: dimension(outer_diameter, "Outer diameter must be positive.")?,
            wall_thickness: dimension(wall_thickness, "Wall thickness must be positive.")?,
        },
        FrameSectionInput::HollowRectangular {
            width,
            height,
            flange_thickness,
            web_thickness,
        } => FrameSectionShape::HollowRectangular {
            width: dimension(width, "Width must be positive.")?,
            height: dimension(height, "Height must be positive.")?,
            flange_thickness: dimension(flange_thickness, "Flange thickness must be positive.")?,
            web_thickness: dimension(web_thickness, "Web thickness must be positive.")?,
        },
    };
    validate_frame_section(shape)?;
    Ok(shape)
}
