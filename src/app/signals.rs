use futures_signals::signal::SignalExt;
use iced::Task;

use super::App;

pub(super) fn redraw(app: &App) -> Task<()> {
    let selection = app.selection.model(app.model.draft());
    let geometry = app.model.geometry();
    let geometry_changes = futures_signals::map_ref! {
        let _nodes = geometry.nodes.signal_ref(|_| ()),
        let _frames = geometry.frames.signal_ref(|_| ()),
        let _shells = geometry.shells.signal_ref(|_| ()),
        let _compaction = geometry.compaction.signal_ref(|change| change.revision),
        let _revision = app.history.changes().dedupe() => ()
    };
    // Wake Iced on signal changes. No feature data travels through update.
    Task::batch([
        Task::run(geometry_changes.to_stream(), |_| ()),
        Task::run(app.project_file.changes().to_stream(), |_| ()),
        Task::run(app.notifications.changes().to_stream(), |_| ()),
        Task::run(app.window.changes().to_stream(), |_| ()),
        Task::run(app.bar.mode().signal().to_stream(), |_| ()),
        Task::run(app.tools.selection().signal().to_stream(), |_| ()),
        Task::run(app.transform.changes().to_stream(), |_| ()),
        Task::run(app.material_form.changes().to_stream(), |_| ()),
        Task::run(app.materials.items().signal_ref(|_| ()).to_stream(), |_| ()),
        Task::run(app.frame_section_form.changes().to_stream(), |_| ()),
        Task::run(app.shell_section_form.changes().to_stream(), |_| ()),
        Task::run(app.shell_sections.signal_ref(|_| ()).to_stream(), |_| ()),
        Task::run(app.frame_sections.items().signal_ref(|_| ()).to_stream(), |_| ()),
        Task::run(app.restraints.items().signal_ref(|_| ()).to_stream(), |_| ()),
        Task::run(app.frame_properties.items().signal_ref(|_| ()).to_stream(), |_| ()),
        Task::run(app.shell_properties.items().signal_ref(|_| ()).to_stream(), |_| ()),
        Task::run(app.loads.state().signal_ref(|_| ()).to_stream(), |_| ()),
        Task::run(app.load_form.changes().to_stream(), |_| ()),
        Task::run(app.run_form.changes().to_stream(), |_| ()),
        Task::run(app.run_report.changes().to_stream(), |_| ()),
        Task::run(app.locker.changes().to_stream(), |_| ()),
        Task::run(app.deformed_shape.changes().to_stream(), |_| ()),
        Task::run(app.frame_diagram.changes().to_stream(), |_| ()),
        Task::run(app.shell_diagram.changes().to_stream(), |_| ()),
        Task::run(app.tree.changes().to_stream(), |_| ()),
        Task::run(app.properties.changes().to_stream(), |_| ()),
        Task::run(app.display.changes().to_stream(), |_| ()),
        Task::run(app.overlays.changes().to_stream(), |_| ()),
        Task::run(app.model.draft().signal_ref(|_| ()).to_stream(), |_| ()),
        Task::run(app.cad.camera().signal().to_stream(), |_| ()),
        Task::run(selection.start.signal().to_stream(), |_| ()),
        Task::run(selection.nodes.signal_ref(|_| ()).to_stream(), |_| ()),
        Task::run(selection.frames.signal_ref(|_| ()).to_stream(), |_| ()),
        Task::run(selection.shells.signal_ref(|_| ()).to_stream(), |_| ()),
    ])
}
