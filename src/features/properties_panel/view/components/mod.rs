mod creation;
mod properties;

use iced::widget::{column, container};
use iced::{Element, Fill};

use super::view_model::NamedOption;
use super::{Message, ViewModel};
use crate::core::components::{panel, scrollable};
use crate::core::theme::sizes;
use crate::models::definitions::frame_section::FrameSectionId;
use crate::models::definitions::material::MaterialId;
use crate::models::state::ModelState;

#[derive(Clone, Copy)]
pub(crate) enum Creation {
    Node,
    Frame,
    Shell,
}

fn materials(data: &ModelState) -> Vec<NamedOption<MaterialId>> {
    data.definitions.materials.iter_sorted().into_iter()
        .map(|(id, m)| NamedOption { id, name: m.name.clone() })
        .collect()
}

fn frame_sections(data: &ModelState) -> Vec<NamedOption<FrameSectionId>> {
    data.definitions.frame_sections.iter_sorted().into_iter()
        .map(|(id, s)| NamedOption { id, name: s.name.clone() })
        .collect()
}

pub(crate) fn view<'a, M: 'a>(
    dark: bool,
    model: &'a ViewModel,
    creation: Option<Creation>,
    tool_form: Option<Element<'a, M>>,
    data: ModelState,
    map_msg: impl Fn(Message) -> M + Copy + 'a,
) -> Element<'a, M> {
    let cursor = data.viewport.cursor;
    let content: Element<'a, M> = if let Some(Creation::Node) = creation {
        form(creation::node(model, &data.creation.node, cursor.and_then(|p| p.world)).map(map_msg))
    } else if let Some(element) = creation {
        let materials = materials(&data);
        if matches!(element, Creation::Shell) {
            form(
                creation::shell(
                    dark,
                    model,
                    &data.geometry.nodes,
                    &data.creation.shell,
                    &materials,
                    &data.definitions.shell_sections,
                )
                .map(map_msg),
            )
        } else {
            let sections = frame_sections(&data);
            form(
                creation::frame(
                    dark,
                    model,
                    &data.geometry.nodes,
                    &data.creation.frame,
                    cursor.and_then(|p| p.node),
                    (&materials, &sections),
                )
                .map(map_msg),
            )
        }
    } else if let Some(content) = tool_form {
        form(content)
    } else {
        properties::view(dark, model, &data).map(map_msg)
    };
    panel(content).height(Fill).width(Fill).into()
}

fn form<'a, M: 'a>(content: Element<'a, M>) -> Element<'a, M> {
    container(scrollable(container(content).padding(sizes::INSET)).height(Fill))
        .padding(sizes::SIDEBAR_PADDING)
        .height(Fill)
        .width(Fill)
        .into()
}

fn coordinate_fields<'a>(
    fields: [Option<&str>; 3],
    preview: Option<[f64; 3]>,
    edit: impl Fn(usize, String) -> Message + Copy + 'a,
) -> iced::widget::Column<'a, Message> {
    use crate::core::components::{component_field, input};

    let mut form = column![].spacing(sizes::FIELD_GAP);
    for (axis, label) in ["X", "Y", "Z"].into_iter().enumerate() {
        let hint = preview.map(|xyz| format!("{:.3}", xyz[axis]));
        let placeholder = hint.as_deref().unwrap_or(if fields[axis].is_none() { "Mixed" } else { "0" });
        form = form.push(component_field(
            label,
            sizes::AXIS_LABEL_WIDTH,
            input(placeholder, fields[axis].unwrap_or_default())
                .on_input(move |value| edit(axis, value)),
        ));
    }
    form
}

fn definition_field<'a, Id: Copy + PartialEq + 'a, M: Clone + 'a>(
    dark: bool,
    label: &'static str,
    items: &[NamedOption<Id>],
    selected: Option<Id>,
    placeholder: &'static str,
    on_select: impl Fn(Id) -> M + 'a,
    on_add: impl Fn() -> M + 'a,
) -> Element<'a, M> {
    use crate::core::components::{dropdown, input};
    let control = if items.is_empty() {
        input(placeholder, "").into()
    } else {
        let selected = selected.and_then(|id| items.iter().find(|item| item.id == id).cloned());
        dropdown(items.to_vec(), selected, placeholder, move |opt| on_select(opt.id))
    };
    definition_row(dark, label, control, "Create new", on_add)
}

fn definition_row<'a, M: Clone + 'a>(
    dark: bool,
    label: &'static str,
    control: Element<'a, M>,
    tooltip: &'static str,
    on_add: impl Fn() -> M + 'a,
) -> Element<'a, M> {
    use crate::core::components::{Icon, field, icon_button};
    use iced::widget::row;

    field(
        label,
        row![control, icon_button(dark, Icon::Add, tooltip, false, || {}).map(move |()| on_add())]
            .spacing(sizes::NAV_GAP)
            .align_y(iced::Alignment::Center),
    )
}
