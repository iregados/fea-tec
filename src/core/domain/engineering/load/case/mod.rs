mod apply;
mod cases;

pub(crate) use crate::core::domain::operation_validate::delete::protected;
pub(crate) use apply::apply_names;
pub(crate) use cases::{default_cases, next_name};
