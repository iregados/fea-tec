use iced::theme::Mode;

use super::dispatch::Shortcut;
use crate::app::state::Output;
use crate::features::output::{deformed_shape, frame_diagram, shell_diagram};
use crate::features::{action_toolbar::Tool, app_bar, cad_view, frame_section, load, material, project_file, properties_panel, run_modal, shell_section, transform, tree_panel, viewport_display};
use crate::main_window;
use crate::models::output::{
    deformed::DeformedView,
    forces::{frame_force::FrameForceView, shell_force::ShellForceView},
};

#[derive(Clone)]
pub(crate) enum OutputResult {
    Deformed(u64, Result<Output<DeformedView>, String>),
    Frame(u64, Result<Output<FrameForceView>, String>),
    Shell(u64, Result<Output<ShellForceView>, String>),
}

#[derive(Clone)]
pub(crate) enum Signal {
    Tick,
    ThemeChanged(Mode),
    Shortcut(Shortcut),
    Window(main_window::Message),
    AppBar(app_bar::Message),
    SelectTool(Tool),
    Display(viewport_display::Message),
    Tree(tree_panel::Message),
    Properties(properties_panel::Message),
    Transform(transform::Message),
    Material(material::Message),
    ShellSection(shell_section::Message),
    Load(load::Message),
    FrameSection(frame_section::Message),
    ResultFileChecked(Result<Option<crate::core::domain::model_lock::ResultFile>, String>),
    ProjectFile(project_file::Message),
    RunModal(run_modal::Message),
    Analysis(crate::app::actions::AnalysisEvent),
    Cad(cad_view::Message),
    DeformedShape(deformed_shape::Message),
    FrameDiagram(frame_diagram::Message),
    ShellDiagram(shell_diagram::Message),
    OutputLoaded(OutputResult),
    DismissNotification(u64),
    PruneNotifications,
}
