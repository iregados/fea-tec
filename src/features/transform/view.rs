use iced::Element;

use super::{Division, Operation, Translation, copy, divide, r#move};
use crate::models::geometry::Geometry;
use crate::models::selection::SelectionModel;

pub(crate) use super::shared::view::ViewModel;

pub(crate) fn divide_view<'a>(
    model: &'a ViewModel,
    geometry: &Geometry,
    selected: &[usize],
    apply: impl Fn(Division) -> Result<(), &'static str> + 'a,
) -> Element<'a, ()> {
    divide::divide_view(&model.division, geometry, selected, apply)
}

pub(crate) fn view<'a>(
    model: &'a ViewModel,
    op: Operation,
    selection: &SelectionModel,
    preview: Option<[f64; 3]>,
    apply: impl Fn(Translation, [f64; 3]) -> Result<(), &'static str> + 'a,
) -> Element<'a, ()> {
    match op {
        Operation::Move => r#move::view::view(model, selection, preview, apply),
        Operation::Copy => copy::view::view(model, selection, preview, apply),
    }
}
