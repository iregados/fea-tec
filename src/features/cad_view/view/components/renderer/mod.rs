mod deformed;
mod extruded;
mod frame_diagram;
mod labels;
mod loads;
mod local_axes;
mod pipeline;
mod restraints;
mod selection;
mod shell_contour;
mod shells;
mod viewport;

use selection::instance_buffer;
pub(super) use viewport::{Pipeline, Viewport};
use viewport::STRIDE;
