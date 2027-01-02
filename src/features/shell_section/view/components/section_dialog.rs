
use iced::widget::{column, container, row, space, text};
use iced::{Alignment, Element, Fill};

use super::super::view_model::{Message, NAME_FIELD, THICKNESS_FIELD, ViewModel};
use crate::core::components::{
    Icon, field, icon_button, input, list, list_delete, list_item, modal, scrollable, text_button,
};
use crate::core::theme::{colors, sizes, typography};

/// Render the shell section library and selected draft in a modal.
pub(crate) fn section_dialog<'a>(
    dark: bool,
    model: &'a ViewModel,
) -> Option<Element<'a, Message>> {
    let session = model.session()?;
    let draft = session.selected.map(|i| &session.items[i]);
    let items = session.items.iter().enumerate().rev().map(|(index, item)| {
        let id = item.id;
        list_item(
            item.name.clone(),
            session.selected == Some(index),
            move || Message::Select(index),
            Some(list_delete(dark, "Delete shell section", move || {
                Message::Delete(index, id)
            })),
        )
    });
    let library = column![
        row![
            text("Shell sections").size(typography::SUBTITLE),
            space::horizontal(),
            icon_button(dark, Icon::Add, "New shell section", false, || Message::Add),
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
                    .id(NAME_FIELD)
                    .on_input(Message::EditName),
            ))
            .push(field(
                "Thickness [m]",
                input("", &item.thickness)
                    .id(THICKNESS_FIELD)
                    .on_input(Message::EditThickness),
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
            container(text_button("Add shell section").on_press(Message::Add))
                .center_x(Fill),
        );
    }
    if let Some(error) = &session.error {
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
        text_button("Save").on_press(Message::Save),
        || Message::Cancel,
    ))
}
