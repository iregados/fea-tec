use iced::widget::{column, container, row, space, text};
use iced::{Alignment, Element, Fill};

use super::ViewModel;
use crate::core::components::{
    Icon, field, icon_button, input, list, list_delete, list_item, modal, scrollable, text_button,
};
use crate::core::theme::{colors, sizes, typography};
use crate::models::shell_section::ShellSectionLibrary;

pub(crate) fn view<'a>(
    dark: bool,
    model: &'a ViewModel,
    save: impl Fn(ShellSectionLibrary) -> Result<(), &'static str> + 'a,
) -> Option<Element<'a, ()>> {
    let state = model.session();
    let session = state.as_ref()?;
    let draft = session.selected.map(|i| &session.items[i]);
    let items = session.items.iter().enumerate().rev().map(|(index, item)| {
        list_item(
            item.name.clone(),
            session.selected == Some(index),
            move || model.select(index),
            Some(list_delete(dark, "Delete shell section", move || {
                model.delete(index)
            })),
        )
    });
    let library = column![
        row![
            text("Shell sections").size(typography::SUBTITLE),
            space::horizontal(),
            icon_button(dark, Icon::Add, "New shell section", false, || model.add()),
        ]
        .align_y(Alignment::Center),
        list(items, "No shell sections yet"),
    ]
    .spacing(sizes::INSET)
    .width(sizes::PROPERTIES_PANEL_WIDTH);

    let mut form = column![].spacing(sizes::FIELD_GAP);
    if let Some(item) = draft {
        form = form
            .push(field(
                "Section name",
                input("", &item.name)
                    .id(super::NAME_FIELD)
                    .on_input(|value| model.edit_name(value)),
            ))
            .push(field(
                "Thickness [m]",
                input("", &item.thickness)
                    .id(super::THICKNESS_FIELD)
                    .on_input(|value| model.edit_thickness(value)),
            ));
        if item.existing {
            form = form.push(
                text("Changes apply to all shells using this section.")
                    .size(typography::SMALL)
                    .style(colors::muted),
            );
        }
    } else {
        form = form.push(
            container(text_button("Add shell section").on_press_with(|| model.add()))
                .center_x(Fill),
        );
    }
    if let Some(error) = session.error {
        form = form.push(text(error).size(typography::SMALL).style(colors::error));
    }
    let title = if draft.is_some_and(|s| s.existing) {
        "Edit shell section"
    } else {
        "Create shell section"
    };
    Some(modal(
        title,
        (
            sizes::SHELL_SECTION_DIALOG_WIDTH,
            sizes::SHELL_SECTION_DIALOG_HEIGHT,
        ),
        row![library, scrollable(form).width(Fill).height(Fill)].spacing(sizes::CONTROL_GAP),
        text_button("Save").on_press_with(move || model.save(&save)),
        || model.cancel(),
    ))
}
