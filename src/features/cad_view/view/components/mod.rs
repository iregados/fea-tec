mod colorbar;
mod info;
mod node_tooltip;
mod renderer;

use std::sync::Arc;

use iced::widget::{container, shader};
use iced::{Element, Event, Fill, Point, Rectangle, keyboard, mouse, window};

use super::{Drag, Message, ViewModel};
use crate::core::theme::colors;
use crate::models::load::{LoadCase, LoadCaseId};
use crate::models::utils::EntityStore;
use crate::models::selection::Intent;
use crate::models::state::{ModelState, SettingsState, WindowState};
use renderer::Viewport;

fn visible_case(loads: &EntityStore<LoadCaseId, LoadCase>, selected: Option<LoadCaseId>) -> Option<&LoadCase> {
    loads.get(selected?)
}

pub(crate) fn view<'a>(
    model: &'a ViewModel,
    mut state: ModelState,
    settings: SettingsState,
    window: WindowState,
    left_drag: Option<Drag>,
    place_enabled: bool,
    cancel_enabled: bool,
) -> Element<'a, Message> {
    state.viewport.caption = super::caption(&state).map(Arc::new);
    let info = info::view(&state.viewport);
    let colorbar = colorbar::view(&state.viewport);
    let tooltip = node_tooltip::NodeTooltip::from_hover(&state);
    let navigation = Navigation {
        state,
        settings,
        window,
        model,
        left_drag,
        place_enabled,
        cancel_enabled,
    };
    let viewport = shader(navigation).width(Fill).height(Fill);
    let mut content = iced::widget::stack![viewport];
    if let Some(info) = info {
        content = content.push(info.map(|()| Message::CloseModals));
    }
    if let Some(colorbar) = colorbar {
        content = content.push(colorbar.map(|()| Message::CloseModals));
    }
    if let Some(tooltip) = tooltip {
        content = content.push(Element::new(tooltip).map(|()| Message::CloseModals));
    }
    container(content)
        .style(|theme| container::Style::default().background(colors::get(theme).viewport))
        .into()
}

struct Navigation<'a> {
    state: ModelState,
    settings: SettingsState,
    window: WindowState,
    left_drag: Option<Drag>,
    model: &'a ViewModel,
    place_enabled: bool,
    cancel_enabled: bool,
}

#[derive(Default)]
struct Input {
    projected: Vec<[f64; 2]>,
    drag: Option<(mouse::Button, Drag, Point)>,
    shift: bool,
}

impl shader::Program<Message> for Navigation<'_> {
    type State = Input;
    type Primitive = Viewport;

    fn update(
        &self,
        input: &mut Self::State,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<shader::Action<Message>> {
        use mouse::{Button, Event as Mouse};

        if self.window.modal_open && matches!(event, Event::Mouse(_)) {
            input.drag = None;
            return None;
        }

        let local = |point: Point| {
            let offset = point - bounds.center();
            [offset.x, offset.y]
        };
        let track = |position: Point, projected: &mut _| {
            bounds.contains(position).then(|| {
                self.model.camera().pick(
                    local(position),
                    &self.state.geometry.nodes,
                    &self.state.geometry.frames,
                    projected,
                    self.state.viewport.visibility,
                    &self.state.geometry.shells,
                )
            })
        };
        let selecting = self.state.viewport.selection_start.is_some();
        match event {
            Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) => {
                input.shift = modifiers.shift();
                return None;
            }
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(keyboard::key::Named::Escape), ..
            }) => {
                let _dragging = input.drag.take().is_some();
                return Some(shader::Action::publish(Message::Select(Intent::Escape)));
            }
            Event::Mouse(Mouse::ButtonPressed(Button::Left))
                if self.left_drag.is_none() && input.drag.is_none() =>
            {
                let position = cursor.position_over(bounds)?;
                let _ = track(position, &mut input.projected);
                if self.place_enabled {
                    let _ = selecting;
                    return Some(shader::Action::publish(Message::Place));
                } else {
                    return Some(shader::Action::publish(Message::Select(Intent::Click)));
                }
            }
            Event::Mouse(Mouse::ButtonPressed(Button::Right)) if input.drag.is_none() => {
                if selecting {
                    cursor.position_over(bounds)?;
                    return Some(shader::Action::publish(Message::Select(Intent::Cancel)));
                }
                if !self.cancel_enabled {
                    return None;
                }
                cursor.position_over(bounds)?;
                return Some(shader::Action::publish(Message::CancelPlace));
            }
            Event::Mouse(Mouse::ButtonPressed(button)) if input.drag.is_none() => {
                let mode = match button {
                    Button::Left => self.left_drag?,
                    Button::Middle if input.shift => Drag::Orbit,
                    Button::Middle => Drag::Pan,
                    _ => return None,
                };
                input.drag = Some((*button, mode, cursor.position_over(bounds)?));
                return Some(shader::Action::publish(Message::Cursor(None)));
            }
            Event::Mouse(Mouse::CursorMoved { position }) => {
                if let Some((_, mode, last)) = input.drag.as_mut() {
                    let delta = *position - *last;
                    *last = *position;
                    let cam = self.model.drag(*mode, [delta.x.into(), delta.y.into()], bounds.height.into());
                    return Some(shader::Action::publish(Message::Camera(cam)));
                }
                // Freeze the shared cursor at the last in-bounds corner until re-entry.
                if !selecting || bounds.contains(*position) {
                    let cur = track(*position, &mut input.projected);
                    return Some(shader::Action::publish(Message::Cursor(cur)));
                }
                return None;
            }
            Event::Mouse(Mouse::ButtonReleased(button)) if input.drag.is_some_and(|(b, ..)| b == *button) => {
                input.drag = None;
                if let Some(position) = cursor.position_over(bounds) {
                    let cur = track(position, &mut input.projected);
                    return Some(shader::Action::publish(Message::Cursor(cur)));
                }
            }
            Event::Mouse(Mouse::CursorLeft) | Event::Window(window::Event::Unfocused) => {
                input.drag = None;
                if matches!(event, Event::Window(_)) {
                    input.shift = false;
                }
                if !selecting {
                    return Some(shader::Action::publish(Message::Cursor(None)));
                }
                return None;
            }
            Event::Mouse(Mouse::WheelScrolled { delta }) => {
                let position = cursor.position_over(bounds)?;
                let cam = self.model.scroll(local(position), *delta);
                return Some(shader::Action::publish(Message::Camera(cam)));
            }
            _ => return None,
        }
        Some(shader::Action::capture())
    }

    fn draw(&self, _: &Self::State, _: mouse::Cursor, bounds: Rectangle) -> Viewport {
        self.model.set_viewport(bounds.width, bounds.height);
        Viewport {
            node_hover_only: self.state.viewport.node_hover_only,
            model_revision: self.state.revision,
            deformed: self.state.viewport.deformed.clone(),
            frame_force: self.state.viewport.frame_force.clone(),
            shell_force: self.state.viewport.shell_force.clone(),
            preview: self.state.viewport.preview,
            dark: self.settings.dark,
            state: self.state.clone(),
            displayed_case: self.state.viewport.displayed_case,
            camera: self.model.camera(),
            visible: self.state.viewport.visibility,
        }
    }
}
