mod polygon;
mod shapes;

use std::sync::Arc;

pub(crate) use polygon::polygon;
use crate::eng::section::SectionError;
use crate::models::definitions::frame_section::{EvaluatedFrameSection, FrameSectionShape};

/// Computes the mesh and properties of a validated section.
pub(crate) fn evaluate(
    shape: FrameSectionShape,
) -> Result<Arc<EvaluatedFrameSection>, SectionError> {
    let polygon = polygon(shape);
    let (mesh, properties) = crate::eng::section::evaluate(&polygon)?;
    Ok(Arc::new(EvaluatedFrameSection {
        shape,
        polygon,
        mesh,
        properties,
    }))
}

/// Increments the highest numbered frame section name.
pub(crate) fn next_name<'a>(names: impl Iterator<Item = &'a str>) -> String {
    crate::core::domain::engineering::util::next_name("Section", names)
}
