use iced::Element;

use crate::app::{App, Signal};
use crate::main_window;
use crate::features::tree_panel;
use crate::app::state::{ModelState, WindowState};

pub(super) fn view(app: &App, state: ModelState, window: WindowState) -> Element<'_, Signal> {
    main_window::tree_panel(
        window.tree_width,
        tree_panel::view(&app.tree, &state, window.height).map(Signal::Tree),
        Signal::Window,
    )
}
