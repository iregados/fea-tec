use iced::Element;

use crate::app::App;
use crate::features::output::{deformed_shape, frame_diagram, shell_diagram};
use crate::features::{frame_section, load, material, run_modal, run_report, shell_section};

pub(super) fn view(app: &App, dark: bool) -> Option<Element<'_, ()>> {
    material::view(dark, &app.material_form, |items| {
        app.commit_materials(items)
    })
    .or_else(|| shell_section::view(dark, &app.shell_section_form, |items| {
        app.commit_shell_sections(items)
    }))
    .or_else(|| load::view(dark, &app.load_form, |names| app.commit_load_names(names)))
    .or_else(|| {
        if let Some(start) = app.run_form.started() {
            return Some(run_report::view(&app.run_report, start));
        }
        let loads = app.loads.state();
        let cases = &loads.lock_ref().cases;
        if let Some(done) = app.run_form.completion(cases) {
            return Some(run_report::completed(
                &app.run_report,
                done.start,
                done.end,
                done.cases,
                done.error,
                || app.run_form.close(),
            ));
        }
        run_modal::view(
            &app.run_form,
            cases,
            app.locker.busy() || app.project_file.is_busy(),
            || run_analysis(app),
        )
    })
    .or_else(|| {
        frame_section::view(dark, &app.frame_section_form, |items| {
            app.commit_frame_sections(items)
        })
    })
    .or_else(|| {
        let overlays = app.overlays.clone();
        deformed_shape::view(
            &app.deformed_shape,
            &app.loads.state().lock_ref().cases,
            || Some((app.project_file.saved_path()?, app.snapshot_project())),
            move |output| overlays.deformed(output),
        )
    })
    .or_else(|| {
        let overlays = app.overlays.clone();
        frame_diagram::view(
            &app.frame_diagram,
            &app.loads.state().lock_ref().cases,
            || Some((app.project_file.saved_path()?, app.snapshot_project())),
            move |output| overlays.frame_diagram(output),
            || {
                let selected = app.frame_diagram.selected_case();
                app.frame_diagram.close();
                app.shell_diagram.open(
                    &app.loads.state().lock_ref().cases,
                    app.overlays.current().shell_diagram(),
                    selected,
                );
            },
        )
    })
    .or_else(|| {
        let overlays = app.overlays.clone();
        shell_diagram::view(
            &app.shell_diagram,
            &app.loads.state().lock_ref().cases,
            || Some((app.project_file.saved_path()?, app.snapshot_project())),
            move |output| overlays.shell_diagram(output),
            || {
                let selected = app.shell_diagram.selected_case();
                app.shell_diagram.close();
                app.frame_diagram.open(
                    &app.loads.state().lock_ref().cases,
                    app.overlays.current().frame_diagram(),
                    selected,
                );
            },
        )
    })
}

fn run_analysis(app: &App) {
    let locker = app.locker.clone();
    let locked = locker.locked();
    let report = app.run_report.clone();
    let files = app.project_file.clone();
    app.run_form.run(
        || app.snapshot_project(),
        move |model| files.prepare_run(model, locked),
        || {
            app.clear_results();
            app.run_report.begin()
        },
        move |path| {
            locker.lock(path);
            report.finish();
        },
    );
}
