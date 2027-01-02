use std::convert::Infallible;

use iced::widget::{container, shader};
use iced::{Element, Event, Fill, Point, Rectangle, keyboard, mouse, window};

use super::super::{Drag, Message, PickCache, ViewModel, build_viewport_caption};
use super::renderer::Viewport;
use super::{colorbar, info, node_tooltip};
use crate::app::state::{Intent, ModelState, SettingsState, WindowState};
use crate::core::theme::colors;

/// Renders the CAD shader viewport and its floating overlay cards.
pub(crate) fn view<'a>(
    model: &'a ViewModel,
    state: ModelState,
    settings: SettingsState,
    window: WindowState,
    left_drag: Option<Drag>,
    place_enabled: bool,
    cancel_enabled: bool,
) -> Element<'a, Message> {
    let caption = build_viewport_caption(&state);
    let info = info::view(&state.viewport, caption.as_ref());
    let colorbar = colorbar::view(&state.viewport);
    let tooltip = node_tooltip::NodeTooltip::from_hover(&state);
    let program = ViewportProgram {
        state,
        settings,
        window,
        model,
        left_drag,
        place_enabled,
        cancel_enabled,
    };
    let viewport = shader(program).width(Fill).height(Fill);
    let mut content = iced::widget::stack![viewport];
    let never = |x: Infallible| match x {};
    if let Some(info) = info {
        content = content.push(info.map(never));
    }
    if let Some(colorbar) = colorbar {
        content = content.push(colorbar.map(never));
    }
    if let Some(tooltip) = tooltip {
        content = content.push(Element::new(tooltip).map(never));
    }
    container(content)
        .style(|theme| container::Style::default().background(colors::get(theme).viewport))
        .into()
}

struct ViewportProgram<'a> {
    state: ModelState,
    settings: SettingsState,
    window: WindowState,
    left_drag: Option<Drag>,
    model: &'a ViewModel,
    place_enabled: bool,
    cancel_enabled: bool,
}

#[derive(Default)]
struct ViewportInput {
    pick: PickCache,
    drag: Option<(mouse::Button, Drag, Point)>,
    shift: bool,
}

impl shader::Program<Message> for ViewportProgram<'_> {
    type State = ViewportInput;
    type Primitive = Viewport;

    /// Handles mouse/keyboard input for navigation, picking, placement, and selection.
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
        let selecting = self.state.viewport.selection_box.is_some();
        let mut track = |position: Point| {
            bounds.contains(position).then(|| {
                let camera = self.model.camera();
                if selecting {
                    return camera.plain_cursor(local(position));
                }
                let mut visible = self.state.viewport.visibility;
                if self.state.viewport.node_hover_only {
                    visible.frames = false;
                    visible.shells = false;
                }
                camera.pick_cursor(
                    local(position),
                    &self.state.geometry.nodes,
                    &self.state.geometry.frames,
                    &self.state.geometry.shells,
                    &mut input.pick,
                    visible,
                )
            })
        };
        match event {
            Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) => {
                input.shift = modifiers.shift();
                return None;
            }
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(keyboard::key::Named::Escape), ..
            }) => {
                input.drag = None;
                return Some(shader::Action::publish(Message::Select(Intent::Escape)));
            }
            Event::Mouse(Mouse::ButtonPressed(Button::Left))
                if self.left_drag.is_none() && input.drag.is_none() =>
            {
                cursor.position_over(bounds)?;
                if self.place_enabled {
                    return Some(shader::Action::publish(Message::Place));
                }
                return Some(shader::Action::publish(Message::Select(Intent::Click)));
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
                    let cur = track(*position);
                    if cur != self.state.viewport.cursor {
                        return Some(shader::Action::publish(Message::Cursor(cur)));
                    }
                }
                return None;
            }
            Event::Mouse(Mouse::ButtonReleased(button)) if input.drag.is_some_and(|(b, ..)| b == *button) => {
                input.drag = None;
                if let Some(position) = cursor.position_over(bounds) {
                    let cur = track(position);
                    return Some(shader::Action::publish(Message::Cursor(cur)));
                }
            }
            Event::Mouse(Mouse::CursorLeft) | Event::Window(window::Event::Unfocused) => {
                input.drag = None;
                if matches!(event, Event::Window(_)) {
                    input.shift = false;
                }
                if !selecting && self.state.viewport.cursor.is_some() {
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

    /// Builds the render primitive for the current viewport state.
    fn draw(&self, _: &Self::State, _: mouse::Cursor, bounds: Rectangle) -> Viewport {
        self.model.set_viewport(bounds.width, bounds.height);
        Viewport {
            state: self.state.clone(),
            dark: self.settings.dark,
            camera: self.model.camera(),
        }
    }
}
