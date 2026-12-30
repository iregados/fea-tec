mod frame;
mod shared;
mod shell;

pub(crate) use frame::{DeformedExtremum, DeformedFrame, INTERVALS, displacement_magnitude};
pub(crate) use shared::{DeformedShape, DeformedView};
pub(crate) use shell::{DeformedCorner, DeformedShell, DeformedShellCorners};
