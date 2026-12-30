mod circular;
mod frame_section_drawing;
mod hollow_circular;
mod hollow_rectangular;
mod i_section;
mod properties;
mod rectangular;
mod t_section;

use iced::widget::{column, container, row, space, text};
use iced::{Alignment, Element, Fill};

use super::super::domain::{Draft, FrameSectionKind, ShapeDraft};
use super::ViewModel;
use crate::core::components::{
    Icon, dropdown, icon_button, input, list, list_delete, list_item, modal, scrollable,
    text_button,
};
use crate::core::theme::{colors, sizes, typography};
use crate::models::frame_section::FrameSection;

pub(crate) fn view<'a>(
    dark: bool,
    model: &'a ViewModel,
    save: impl Fn(Vec<FrameSection>) + 'a,
) -> Option<Element<'a, ()>> {
    let state = model.session();
    let session = state.as_ref()?;
    let draft = session.selected.map(|index| &session.items[index]);

    let items = session.items.iter().enumerate().rev().map(|(index, item)| {
        list_item(
            item.name.clone(),
            session.selected == Some(index),
            move || model.select(index),
            Some(list_delete(dark, "Delete section", move || model.delete(index))),
        )
    });

    let library = column![
        row![
            text("Sections").size(typography::SUBTITLE),
            space::horizontal(),
            icon_button(dark, Icon::Add, "New section", false, || model.add()),
        ]
        .align_y(Alignment::Center),
        list(items, "No sections yet"),
    ]
    .spacing(sizes::INSET)
    .width(sizes::PROPERTIES_PANEL_WIDTH);

    let main: Element<'a, ()> = match draft {
        Some(draft) => frame_section_workspace(dark, model, session.id, draft, session.error),
        None => empty_state(session.items.is_empty(), model),
    };

    let editing = draft.is_some_and(|item| item.existing);
    let actions = text_button("Save").on_press_with(move || model.save(&save));

    Some(modal(
        if editing { "Edit section" } else { "Create section" },
        (sizes::SECTION_DIALOG_WIDTH, sizes::SECTION_DIALOG_HEIGHT),
        row![library, main].spacing(sizes::CONTROL_GAP),
        actions,
        || model.cancel(),
    ))
}

fn empty_state<'a>(no_frame_sections: bool, model: &'a ViewModel) -> Element<'a, ()> {
    let prompt = if no_frame_sections {
        "No sections created yet."
    } else {
        "Select a section or add a new one."
    };
    container(
        column![
            text(prompt).size(typography::NORMAL).style(colors::muted),
            text_button("Add section").on_press_with(|| model.add()),
        ]
        .spacing(sizes::FIELD_GAP)
        .align_x(Alignment::Center),
    )
    .center(Fill)
    .into()
}

fn frame_section_workspace<'a>(
    dark: bool,
    model: &'a ViewModel,
    session_id: u64,
    draft: &Draft,
    session_error: Option<&'static str>,
) -> Element<'a, ()> {
    let kind_controls: Element<'a, ()> = match draft.kind() {
        None => column![
            dropdown(FrameSectionKind::ALL, None, "Select a section type", |kind| {
                model.set_kind(kind)
            }),
            text("Section type cannot be changed once set.")
                .size(typography::SMALL)
                .style(colors::muted),
        ]
        .spacing(sizes::NAV_GAP)
        .into(),
        Some(kind) => input("", &kind.to_string()).into(),
    };

    let mut form = column![
        column![
            text("Section name").size(typography::NORMAL),
            input("", draft.name.as_str()).on_input(|value| model.edit_name(value)),
        ],
        column![text("Section type").size(typography::NORMAL), kind_controls]
            .spacing(sizes::NAV_GAP),
    ]
    .spacing(sizes::FIELD_GAP);

    form = match draft.shape.as_ref() {
        Some(ShapeDraft::Rectangular { width, height }) => {
            form.push(rectangular::inputs(model, width, height))
        }
        Some(ShapeDraft::Circular { diameter }) => form.push(circular::inputs(model, diameter)),
        Some(ShapeDraft::TSection {
            flange_width,
            height,
            flange_thickness,
            web_thickness,
        }) => form.push(t_section::inputs(
            model,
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
        }) => form.push(i_section::inputs(
            model,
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
        }) => form.push(hollow_circular::inputs(model, outer_diameter, wall_thickness)),
        Some(ShapeDraft::HollowRectangular {
            width,
            height,
            flange_thickness,
            web_thickness,
        }) => form.push(hollow_rectangular::inputs(
            model,
            width,
            height,
            flange_thickness,
            web_thickness,
        )),
        None => form,
    };

    if let Some(error) = session_error.or_else(|| draft.eval_error()) {
        form = form.push(text(error).size(typography::SMALL).style(colors::error));
    }

    let editor = scrollable(form).width(Fill).height(Fill);
    let handle = draft.polygon().map(|polygon| {
        let key = (session_id, draft.id, draft.eval_seq, draft.eval_tag(), dark);
        model.preview_svg(key, || {
            frame_section_drawing::build_svg(
                dark,
                polygon,
                draft.mesh(),
                draft.properties().map(|p| p.centroid),
            )
        })
    });
    let preview = column![
        frame_section_drawing::frame_section_drawing(handle, draft.mesh(), draft.is_loading()),
        properties::properties_block(draft),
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
