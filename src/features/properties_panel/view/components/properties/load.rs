use iced::widget::{column, text};
use iced::Element;

use super::super::super::super::domain::{LoadSummary, format_field_value};
use super::super::super::{Message, ViewModel};
use super::super::super::view_model::NamedOption;
use crate::core::components::{component_field, dropdown, field, input, tab_selector};
use crate::core::theme::{colors, sizes, typography};
use crate::models::load::{LoadCoordSystem, DEAD_ID, LoadCase, LoadCaseId};
use crate::models::utils::EntityStore;

pub(super) fn case_options(loads: &EntityStore<LoadCaseId, LoadCase>) -> Vec<NamedOption<LoadCaseId>> {
    loads
        .iter_sorted()
        .into_iter()
        .map(|(id, c)| NamedOption { id, name: c.name.clone() })
        .collect()
}

pub(super) struct LoadFormSpec<'a, const N: usize> {
    pub(super) dark: bool,
    pub(super) case_options: Vec<NamedOption<LoadCaseId>>,
    pub(super) active_case: Option<&'a LoadCase>,
    pub(super) base: LoadSummary<N>,
    pub(super) edits: Option<&'a super::super::super::view_model::LoadEdits<N>>,
    pub(super) labels: fn(LoadCoordSystem) -> [&'static str; N],
    pub(super) unit_hint: &'static str,
}

pub(super) fn view<'a, const N: usize>(
    _model: &'a ViewModel,
    spec: LoadFormSpec<'_, N>,
    on_add_case: impl Fn() -> Message + 'a,
    set_coord: impl Fn(LoadCaseId, LoadCoordSystem) -> Message + Copy + 'a,
    edit_field: impl Fn(LoadCaseId, usize, String) -> Message + Copy + 'a,
) -> Element<'a, Message> {
    let dark = spec.dark;
    let active_case = spec.active_case;
    let base = spec.base;
    let edits = spec.edits;
    let labels = spec.labels;
    let unit_hint = spec.unit_hint;
    let case_options = spec.case_options;
    let case_id = active_case.map_or(DEAD_ID, |c| c.id);
    let effective_coord = edits.and_then(|edit| edit.coord).or(base.coord);
    let selected_case = active_case.map(|c| NamedOption { id: c.id, name: c.name.clone() });

    let selector = dropdown(case_options, selected_case, "Load case", |opt| {
        Message::SetLoadCase(opt.id)
    });
    let case_field = super::super::definition_row(
        dark, "Load case", selector, "New load case", on_add_case,
    );
    let mut form = column![case_field].spacing(sizes::FIELD_GAP);

    if let Some(case) = active_case {
        form = form.push(
            text(format!("{} · self-weight ×{}", case.kind, case.self_weight_factor))
                .size(typography::SMALL)
                .style(colors::muted),
        );
    }

    form = form.push(tab_selector(
        [LoadCoordSystem::Global, LoadCoordSystem::Local],
        effective_coord,
        move |c| set_coord(case_id, c),
    ));

    if effective_coord.is_none() {
        form = form.push(
            text("Coordinate system: Mixed")
                .size(typography::SMALL)
                .style(colors::muted),
        );
    }

    let width = if effective_coord.is_some() {
        sizes::LOAD_LABEL_WIDTH
    } else {
        sizes::MIXED_LOAD_LABEL_WIDTH
    };
    let mut components = column![].spacing(sizes::FIELD_GAP);
    let global = labels(LoadCoordSystem::Global);
    let local = labels(LoadCoordSystem::Local);
    for index in 0..N {
        let label = match effective_coord {
            Some(LoadCoordSystem::Global) => global[index].to_owned(),
            Some(LoadCoordSystem::Local) => local[index].to_owned(),
            None => format!("{}/{}", global[index], local[index]),
        };
        let (value, placeholder) = if let Some(edited) = edits.and_then(|edit| edit.fields[index].as_ref()) {
            (edited.clone(), "0")
        } else if let Some(v) = base.values[index] {
            (format_field_value(v), "0")
        } else {
            (String::new(), "Mixed")
        };
        components = components.push(component_field(
            label,
            width,
            input(placeholder, &value).on_input(move |v| edit_field(case_id, index, v)),
        ));
    }
    form.push(field(unit_hint, components)).into()
}
