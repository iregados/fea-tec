mod components;
mod view_model;

pub(crate) use view_model::ViewModel;

pub(crate) fn panel(model: &ViewModel) -> Option<iced::Element<'_, ()>> {
    let items = model.current();
    if items.is_empty() {
        return None;
    }
    Some(components::panel(items, |id| model.dismiss(id)))
}
