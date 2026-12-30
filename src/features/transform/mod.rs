mod copy;
mod data {}
mod delete;
mod divide;
mod domain;
mod r#move;
mod shared;
mod view;

pub(crate) use delete::delete_selected;
pub(crate) use divide::{Division, plan_division};
pub(crate) use domain::{Operation, TransformPlan, Translation};
pub(crate) use view::{ViewModel, divide_view, view};

use crate::models::geometry::{Geometry, ShellContext};
use crate::models::selection::SelectionModel;

pub(crate) fn plan(
    geometry: &Geometry,
    selection: &SelectionModel,
    action: Translation,
    delta: [f64; 3],
    shells: &ShellContext<'_>,
) -> Result<TransformPlan, &'static str> {
    let input = domain::TranslationInput {
        nodes: &geometry.nodes.lock_ref(),
        frames: &geometry.frames.lock_ref(),
        shells: &geometry.shells.lock_ref(),
        selected_frames: &selection.frames.lock_ref(),
        selected_shells: &selection.shells.lock_ref(),
        delta,
        shells_ctx: shells,
    };
    input.plan(&selection.nodes.lock_ref(), action)
}
