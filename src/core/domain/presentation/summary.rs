use crate::models::assignments::Restraint;
use crate::models::definitions::frame_section::FrameSectionShape;
use crate::models::load::{FrameLoad, NodeLoad, ShellLoad};

/// Format a nodal restraint into a compact human-readable summary.
pub(crate) fn restraint_summary(restraint: Restraint) -> String {
    if restraint == Restraint::FIXED {
        return "Fixed".into();
    }
    if restraint == Restraint::PINNED {
        return "Pinned".into();
    }
    if restraint == Restraint::FREE {
        return "Free".into();
    }
    const LABELS: [&str; 6] = ["U1", "U2", "U3", "R1", "R2", "R3"];
    LABELS
        .into_iter()
        .enumerate()
        .filter_map(|(i, label)| restraint.get(i).then_some(label))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Format nonzero nodal force and moment components with coordinate system prefix.
pub(crate) fn format_node_load(load: NodeLoad) -> String {
    let text = NodeLoad::labels(load.coord)
        .into_iter()
        .enumerate()
        .map(|(i, label)| (label, load.get(i), if i < 3 { "kN" } else { "kN·m" }))
        .filter(|(_, v, _)| *v != 0.0)
        .map(|(name, v, unit)| format!("{name} {v} {unit}"))
        .collect::<Vec<_>>()
        .join(", ");
    if text.is_empty() {
        "None".into()
    } else {
        format!("[{}] {text}", load.coord)
    }
}

/// Format nonzero uniform frame load components with coordinate system prefix.
pub(crate) fn format_frame_load(load: FrameLoad) -> String {
    let text = FrameLoad::labels(load.coord)
        .into_iter()
        .zip(load.uniform)
        .filter(|(_, v)| *v != 0.0)
        .map(|(name, v)| format!("{name} {v} kN/m"))
        .collect::<Vec<_>>()
        .join(", ");
    if text.is_empty() {
        "None".into()
    } else {
        format!("[{}] {text}", load.coord)
    }
}

/// Format nonzero uniform shell load components with coordinate system prefix.
pub(crate) fn format_shell_load(load: ShellLoad) -> String {
    let text = ShellLoad::labels(load.coord)
        .into_iter()
        .zip(load.uniform)
        .filter(|(_, v)| *v != 0.0)
        .map(|(name, v)| format!("{name} {v} kN/m²"))
        .collect::<Vec<_>>()
        .join(", ");
    if text.is_empty() {
        "None".into()
    } else {
        format!("[{}] {text}", load.coord)
    }
}

/// Format a frame section shape into a concise dimension description.
pub(crate) fn frame_section_shape_summary(shape: &FrameSectionShape) -> String {
    match shape {
        FrameSectionShape::Rectangular { width, height } => {
            format!("Rectangle  {width} × {height} m")
        }
        FrameSectionShape::Circular { diameter } => format!("Circle  Ø {diameter} m"),
        FrameSectionShape::TSection {
            flange_width,
            height,
            flange_thickness,
            web_thickness,
        } => {
            format!("T  {flange_width} × {height} m (tf {flange_thickness}, tw {web_thickness})")
        }
        FrameSectionShape::ISection {
            top_flange_width,
            bottom_flange_width,
            height,
            top_flange_thickness,
            bottom_flange_thickness,
            web_thickness,
        } => {
            format!(
                "I  {top_flange_width}/{bottom_flange_width} × {height} m (tf {top_flange_thickness}/{bottom_flange_thickness}, tw {web_thickness})"
            )
        }
        FrameSectionShape::HollowCircular {
            outer_diameter,
            wall_thickness,
        } => format!("Hollow circle  Ø {outer_diameter} × {wall_thickness} m"),
        FrameSectionShape::HollowRectangular {
            width,
            height,
            flange_thickness,
            web_thickness,
        } => format!(
            "Hollow rectangle  {width} × {height} m (tf {flange_thickness}, tw {web_thickness})"
        ),
    }
}
