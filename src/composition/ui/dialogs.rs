use iced::Element;

use crate::app::{App, Signal};
use crate::models::state::{LoadsState, SettingsState};
use crate::features::output::{deformed_shape, frame_diagram, shell_diagram};
use crate::features::{frame_section, load, material, run_modal, run_report, shell_section};

pub(super) fn view<'a>(
    app: &'a App,
    settings: SettingsState,
    loads: &LoadsState,
) -> Option<Element<'a, Signal>> {
    let dark = settings.dark;
    material::view(dark, &app.material_form)
        .map(|el| el.map(Signal::Material))
        .or_else(|| shell_section::view(dark, &app.shell_section_form).map(|el| el.map(Signal::ShellSection)))
        .or_else(|| load::view(dark, &app.load_form).map(|el| el.map(Signal::Load)))
        .or_else(|| {
            if let Some(start) = app.run_form.started() {
                return Some(run_report::view(&app.run_report, start).map(|()| Signal::Tick));
            }
            let cases = loads;
            if let Some((start, end, cases, error)) = app.run_form.completion(cases) {
                return Some(
                    run_report::completed(
                        &app.run_report,
                        start,
                        end,
                        cases,
                        error,
                        || {},
                    )
                    .map(|()| Signal::RunModal(run_modal::Message::Close)),
                );
            }
            run_modal::view(&app.run_form, cases, app.locker.busy() || app.project_file.is_busy())
                .map(|el| el.map(Signal::RunModal))
        })
        .or_else(|| {
            frame_section::view(dark, &app.frame_section_form).map(|el| el.map(Signal::FrameSection))
        })
    .or_else(|| deformed_shape::view(&app.deformed_shape, loads).map(|el| el.map(Signal::DeformedShape)))
    .or_else(|| frame_diagram::view(&app.frame_diagram, loads).map(|el| el.map(Signal::FrameDiagram)))
    .or_else(|| shell_diagram::view(&app.shell_diagram, loads).map(|el| el.map(Signal::ShellDiagram)))
}
