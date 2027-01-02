mod copy;
pub(crate) mod divide;
mod r#move;
mod util;

pub(crate) use divide::{
    DivideSelection, Division, Method as DivideMethod, plan_division, preview_division,
    summarize_selection,
};
pub(crate) use r#move::plan_move;
pub(crate) use util::{
    MoveResult, between, capture_assignments, copied_elements, moved_elements,
};
