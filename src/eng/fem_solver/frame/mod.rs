pub(super) mod loads;
pub(super) mod local_matrix;
mod resolve;
pub(super) mod rotation;

pub(in crate::eng::fem_solver) use resolve::{
    AXES_TOL, Rigidity, dot, frame_length, frame_line_load, frames, shear_parameter,
    valid_node_axes,
};
