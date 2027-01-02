mod batch;
mod shell;
mod target;

pub(super) use batch::ExtrudedBatch;
pub(super) use target::EXTRUDED_MSAA_SAMPLES;
use super::{Viewport, instance_buffer, shells::position_bind_group};

pub(super) const INSTANCE_STRIDE: u64 = size_of::<[f32; 9]>() as u64;
