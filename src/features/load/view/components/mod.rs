use iced::widget::{column, container, row, space, text};
use iced::{Alignment, Element, Fill};

use super::ViewModel;
use crate::core::components::{
    Icon, icon_button, input, list, list_delete, list_item, modal, text_button,
};
use crate::core::theme::{colors, sizes, typography};
use crate::models::load::LoadName;

pub(crate) fn view<'a>(
    dark: bool,
    model: &'a ViewModel,
    save: impl Fn(&[LoadName]) + 'a,
) -> Option<Element<'a, ()>> {
    let state = model.session();
    let session = state.as_ref()?;
    let items = session.items.iter().enumerate().rev().map(|(index, item)| {
        let action = (!item.protected())
            .then(|| list_delete(dark, "Delete load", move || model.delete(index)));
        let label = if item.name.trim().is_empty() {
            "New load".to_owned()
        } else {
            item.name.clone()
        };
        list_item(label, session.selected == Some(index), move || model.select(index), action)
    });
    let library = column![
        row![
            text("Loads").size(typography::SUBTITLE),
            space::horizontal(),
            icon_button(dark, Icon::Add, "New load", false, || model.add()),
        ]
        .align_y(Alignment::Center),
        list(items, "No loads yet"),
    ]
    .spacing(sizes::INSET)
    .width(sizes::PROPERTIES_PANEL_WIDTH);

    let selected = session.selected.map(|index| &session.items[index]);
    let editor: Element<'a, ()> = match selected {
        Some(item) if !item.protected() => {
            let mut form = column![
                text("Load name").size(typography::NORMAL),
                input("", &item.name).id(super::NAME_FIELD).on_input(|value| model.edit(value)),
            ]
            .spacing(sizes::FIELD_GAP);
            if let Some(error) = session.error {
                form = form.push(text(error).size(typography::SMALL).style(colors::error));
            }
            form.width(Fill).into()
        }
        _ => {
            let hint = if selected.is_some() {
                "DEAD cannot be renamed or deleted."
            } else {
                "Select a load or add a new one."
            };
            container(column![
                text(hint).size(typography::NORMAL).style(colors::muted),
                text_button("Add load").on_press_with(|| model.add()),
            ].spacing(sizes::FIELD_GAP).align_x(Alignment::Center)).center(Fill).into()
        }
    };
    Some(modal(
        "Load names",
        (sizes::LOAD_DIALOG_WIDTH, sizes::LOAD_DIALOG_HEIGHT),
        row![library, editor].spacing(sizes::CONTROL_GAP),
        text_button("Save").on_press_with(move || model.save(&save)),
        || model.cancel(),
    ))
}
