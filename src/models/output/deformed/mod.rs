mod frame_deformed;
mod shared;
mod shell_deformed;

pub(crate) use frame_deformed::{DeformedExtremum, DeformedFrame, INTERVALS};
pub(crate) use shared::{DeformedShape, DeformedView};
pub(crate) use shell_deformed::{DeformedCorner, DeformedShell, DeformedShellCorners};
