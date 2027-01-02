use iced::widget::{column, container, row, space, text};
use iced::{Alignment, Element, Fill};

use super::super::super::domain::{Draft, FrameSectionKind, ShapeDraft};
use super::super::{Message, ViewModel};
use super::{circular, frame_section_drawing, hollow_circular, hollow_rectangular, i_section,
    properties, rectangular, t_section};
use crate::core::components::{
    Icon, dropdown, field, icon_button, input, list, list_delete, list_item, modal, scrollable,
    text_button,
};
use crate::core::theme::{colors, sizes, typography};

/// Render the section library and selected draft in one modal.
pub(crate) fn section_dialog<'a>(
    dark: bool,
    model: &'a ViewModel,
) -> Option<Element<'a, Message>> {
    let session = model.session()?;
    let draft = session.selected.map(|index| &session.items[index]);

    let items = session.items.iter().enumerate().rev().map(|(index, item)| {
        let id = item.frame_section_id;
        list_item(
            item.name.clone(),
            session.selected == Some(index),
            move || Message::Select(index),
            Some(list_delete(dark, "Delete section", move || {
                Message::Delete(index, id)
            })),
        )
    });

    let library = column![
        row![
            text("Sections").size(typography::SUBTITLE),
            space::horizontal(),
            icon_button(dark, Icon::Add, "New section", false, || {}).map(|()| Message::Add),
        ]
        .align_y(Alignment::Center),
        list(items, "No sections yet"),
    ]
    .spacing(sizes::INSET)
    .width(sizes::PROPERTIES_PANEL_WIDTH);

    let main: Element<'a, Message> = match draft {
        Some(draft) => frame_section_workspace(dark, model, session.id, draft, session.error.as_deref()),
        None => empty_section_library(session.items.is_empty()),
    };

    let editing = draft.is_some_and(|item| item.existing);
    let actions = text_button("Save").on_press(Message::Save);

    Some(modal(
        if editing { "Edit section" } else { "Create section" },
        (sizes::SECTION_DIALOG_WIDTH, sizes::SECTION_DIALOG_HEIGHT),
        row![library, main].spacing(sizes::CONTROL_GAP),
        actions,
        || Message::Cancel,
    ))
}

/// Offer a new draft when no section is selected.
fn empty_section_library<'a>(no_frame_sections: bool) -> Element<'a, Message> {
    let prompt = if no_frame_sections {
        "No sections created yet."
    } else {
        "Select a section or add a new one."
    };
    container(
        column![
            text(prompt).size(typography::NORMAL).style(colors::muted),
            text_button("Add section").on_press(Message::Add),
        ]
        .spacing(sizes::FIELD_GAP)
        .align_x(Alignment::Center),
    )
    .center(Fill)
    .into()
}

/// Render the selected section form, preview and property values.
fn frame_section_workspace<'a>(
    dark: bool,
    model: &'a ViewModel,
    session_id: u64,
    draft: &Draft,
    session_error: Option<&str>,
) -> Element<'a, Message> {
    let kind_controls: Element<'a, Message> = match draft.kind() {
        None => column![
            dropdown(FrameSectionKind::ALL, None, "Select a section type", Message::SelectKind),
            text("Section type cannot be changed once set.")
                .size(typography::SMALL)
                .style(colors::muted),
        ]
        .spacing(sizes::NAV_GAP)
        .into(),
        Some(kind) => input("", &kind.to_string()).into(),
    };

    let mut form = column![
        field("Section name", input("", &draft.name).on_input(Message::EditName)),
        field("Section type", kind_controls),
    ]
    .spacing(sizes::FIELD_GAP);

    form = match draft.shape.as_ref() {
        Some(ShapeDraft::Rectangular { width, height }) => {
            form.push(rectangular::rectangular_dimensions(width, height))
        }
        Some(ShapeDraft::Circular { diameter }) => form.push(circular::circular_dimensions(diameter)),
        Some(ShapeDraft::TSection {
            flange_width,
            height,
            flange_thickness,
            web_thickness,
        }) => form.push(t_section::t_section_dimensions(
            flange_width,
            height,
            flange_thickness,
            web_thickness,
        )),
        Some(ShapeDraft::ISection {
            top_flange_width,
            bottom_flange_width,
            height,
            top_flange_thickness,
            bottom_flange_thickness,
            web_thickness,
        }) => form.push(i_section::i_section_dimensions(
            top_flange_width,
            bottom_flange_width,
            height,
            top_flange_thickness,
            bottom_flange_thickness,
            web_thickness,
        )),
        Some(ShapeDraft::HollowCircular {
            outer_diameter,
            wall_thickness,
        }) => form.push(hollow_circular::hollow_circular_dimensions(outer_diameter, wall_thickness)),
        Some(ShapeDraft::HollowRectangular {
            width,
            height,
            flange_thickness,
            web_thickness,
        }) => form.push(hollow_rectangular::hollow_rectangular_dimensions(
            width,
            height,
            flange_thickness,
            web_thickness,
        )),
        None => form,
    };

    if let Some(error) = session_error.or_else(|| draft.eval_error()) {
        form = form.push(text(error.to_owned()).size(typography::SMALL).style(colors::error));
    }

    let editor = scrollable(form).width(Fill).height(Fill);
    let handle = draft.polygon().map(|polygon| {
        let key = (session_id, draft.id, draft.eval_seq, draft.eval_tag(), dark);
        model.preview_svg(key, || {
            frame_section_drawing::section_preview_svg(
                dark,
                polygon,
                draft.mesh(),
                draft.properties().map(|p| p.centroid),
            )
        })
    });
    let preview = column![
        frame_section_drawing::frame_section_drawing(handle, draft.mesh(), draft.is_loading())
            .map(|()| Message::Cancel),
        properties::section_properties(draft).map(|()| Message::Cancel),
    ]
    .spacing(sizes::FIELD_GAP)
    .width(sizes::SECTION_PREVIEW_WIDTH)
    .height(Fill);

    row![editor, preview]
        .spacing(sizes::CONTROL_GAP)
        .width(Fill)
        .height(Fill)
        .into()
}
