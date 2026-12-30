mod colorbar;
mod info;
mod node_tooltip;
mod renderer;

use std::sync::Arc;

use iced::widget::{container, shader};
use iced::{Element, Event, Fill, Point, Rectangle, keyboard, mouse, window};

use super::{Drag, ViewModel};
use crate::models::visibility::Visibility;
use crate::models::frame_property::FrameProperty;
use futures_signals::signal::ReadOnlyMutable;
use std::collections::BTreeMap;
use crate::core::theme::colors;
use crate::models::geometry::{Geometry, Pick};
use crate::models::load::{LoadCase, LoadCaseId, LoadState};
use crate::models::material::Material;
use crate::models::restraint::RestraintMap;
use crate::models::frame_section::FrameSection;
use crate::models::shell_property::ShellProperty;
use crate::models::shell_section::ShellSectionLibrary;
use crate::models::selection::{Intent, SelectionModel};
use renderer::Viewport;

fn visible_case(loads: &LoadState, selected: Option<LoadCaseId>) -> Option<&LoadCase> {
    loads.case(selected?)
}

pub(crate) struct ViewOptions {
    pub modal_open: bool,
    pub node_hover_only: bool,
    pub model_revision: u64,
    pub deformed: Option<Arc<crate::models::deformed::DeformedView>>,
    pub frame_force: Option<Arc<crate::models::frame_force::FrameForceView>>,
    pub shell_force: Option<Arc<crate::models::shell_force::ShellForceView>>,
    pub preview: Option<[f64; 3]>,
    pub visible: Visibility,
    pub frame_properties: ReadOnlyMutable<BTreeMap<usize, FrameProperty>>,
    pub shell_properties: ReadOnlyMutable<BTreeMap<usize, ShellProperty>>,
    pub shell_sections: ReadOnlyMutable<ShellSectionLibrary>,
    pub materials: ReadOnlyMutable<Vec<Material>>,
    pub frame_sections: ReadOnlyMutable<Vec<FrameSection>>,
    pub loads: ReadOnlyMutable<LoadState>,
    pub displayed_case: ReadOnlyMutable<Option<LoadCaseId>>,
    pub dark: bool,
    pub left_drag: Option<Drag>,
    pub geometry: Geometry,
    pub restraints: Arc<RestraintMap>,
    pub selection: SelectionModel,
}

pub(crate) fn view<'a>(
    model: &'a ViewModel,
    options: ViewOptions,
    select: impl Fn(Intent) + 'a,
    track: impl Fn(Option<Pick>) + 'a,
    place: Option<impl Fn() + 'a>,
    cancel_place: Option<impl Fn() + 'a>,
) -> Element<'a, ()> {
    let info = info::view(&options);
    let colorbar = colorbar::view(&options);
    let tooltip = node_tooltip::NodeTooltip::from_hover(&options);
    let navigation = Navigation {
        geometry: options.geometry.clone(),
        restraints: options.restraints.clone(),
        selection: options.selection.clone(),
        options,
        model,
        select,
        track,
        place,
        cancel_place,
    };
    let viewport = shader(navigation).width(Fill).height(Fill);
    let mut content = iced::widget::stack![viewport];
    if let Some(info) = info {
        content = content.push(info);
    }
    if let Some(colorbar) = colorbar {
        content = content.push(colorbar);
    }
    if let Some(tooltip) = tooltip {
        content = content.push(Element::new(tooltip));
    }
    container(content)
        .style(|theme| container::Style::default().background(colors::get(theme).viewport))
        .into()
}

struct Navigation<'a, F, C, S, T> {
    options: ViewOptions,
    model: &'a ViewModel,
    geometry: Geometry,
    restraints: Arc<RestraintMap>,
    selection: SelectionModel,
    select: S,
    track: T,
    place: Option<F>,
    cancel_place: Option<C>,
}

#[derive(Default)]
struct Input {
    projected: Vec<[f64; 2]>,
    drag: Option<(mouse::Button, Drag, Point)>,
    shift: bool,
}

impl<F: Fn(), C: Fn(), S: Fn(Intent), T: Fn(Option<Pick>)> shader::Program<()>
    for Navigation<'_, F, C, S, T>
{
    type State = Input;
    type Primitive = Viewport;

    fn update(
        &self,
        input: &mut Self::State,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<shader::Action<()>> {
        use mouse::{Button, Event as Mouse};

        if self.options.modal_open && matches!(event, Event::Mouse(_)) {
            input.drag = None;
            return None;
        }

        let local = |point: Point| {
            let offset = point - bounds.center();
            [offset.x, offset.y]
        };
        let mut track = |position: Point| {
            let pick = bounds.contains(position).then(|| {
                self.model.camera().get().pick(
                    local(position),
                    &self.geometry.nodes.lock_ref(),
                    &self.geometry.frames.lock_ref(),
                    &mut input.projected,
                    self.options.visible,
                    &self.geometry.shells.lock_ref(),
                )
            });
            (self.track)(pick);
        };
        let selecting = self.selection.start.get().is_some();
        match event {
            Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) => {
                input.shift = modifiers.shift();
                return None;
            }
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(keyboard::key::Named::Escape), ..
            }) => {
                let dragging = input.drag.take().is_some();
                (self.select)(Intent::Escape);
                if dragging && let Some(position) = cursor.position_over(bounds) {
                    track(position);
                }
            }
            Event::Mouse(Mouse::ButtonPressed(Button::Left))
                if self.options.left_drag.is_none() && input.drag.is_none() =>
            {
                let position = cursor.position_over(bounds)?;
                track(position);
                if let Some(place) = &self.place {
                    if selecting {
                        (self.select)(Intent::Cancel);
                    }
                    place();
                    track(position);
                } else {
                    (self.select)(Intent::Click);
                }
            }
            Event::Mouse(Mouse::ButtonPressed(Button::Right)) if input.drag.is_none() => {
                let cancel = self.cancel_place.as_ref()?;
                cursor.position_over(bounds)?;
                cancel();
            }
            Event::Mouse(Mouse::ButtonPressed(button)) if input.drag.is_none() => {
                let mode = match button {
                    Button::Left => self.options.left_drag?,
                    Button::Middle if input.shift => Drag::Orbit,
                    Button::Middle => Drag::Pan,
                    _ => return None,
                };
                input.drag = Some((*button, mode, cursor.position_over(bounds)?));
                (self.track)(None);
                if selecting {
                    (self.select)(Intent::Cancel);
                }
            }
            Event::Mouse(Mouse::CursorMoved { position }) => {
                if let Some((_, mode, last)) = input.drag.as_mut() {
                    let delta = *position - *last;
                    *last = *position;
                    self.model.drag(*mode, [delta.x.into(), delta.y.into()], bounds.height.into());
                    return Some(shader::Action::capture());
                }
                // Freeze the shared pick at the last in-bounds corner until re-entry.
                if !selecting || bounds.contains(*position) {
                    track(*position);
                }
                return None;
            }
            Event::Mouse(Mouse::ButtonReleased(button)) if input.drag.is_some_and(|(b, ..)| b == *button) => {
                input.drag = None;
                if let Some(position) = cursor.position_over(bounds) {
                    track(position);
                }
            }
            Event::Mouse(Mouse::CursorLeft) | Event::Window(window::Event::Unfocused) => {
                input.drag = None;
                if !selecting {
                    (self.track)(None);
                }
                if matches!(event, Event::Window(_)) {
                    input.shift = false;
                }
                return None;
            }
            Event::Mouse(Mouse::WheelScrolled { delta }) => {
                let position = cursor.position_over(bounds)?;
                self.model.scroll(local(position), *delta);
                if input.drag.is_none() {
                    track(position);
                }
            }
            _ => return None,
        }
        Some(shader::Action::capture())
    }

    fn draw(&self, _: &Self::State, _: mouse::Cursor, bounds: Rectangle) -> Viewport {
        self.model.set_viewport(bounds.width, bounds.height);
        Viewport {
            node_hover_only: self.options.node_hover_only,
            model_revision: self.options.model_revision,
            materials: self.options.materials.clone(),
            deformed: self.options.deformed.clone(),
            frame_force: self.options.frame_force.clone(),
            shell_force: self.options.shell_force.clone(),
            preview: self.options.preview,
            dark: self.options.dark,
            selection: self.selection.clone(),
            geometry: self.geometry.clone(),
            restraints: self.restraints.clone(),
            frame_properties: self.options.frame_properties.clone(),
            shell_properties: self.options.shell_properties.clone(),
            shell_sections: self.options.shell_sections.clone(),
            frame_sections: self.options.frame_sections.clone(),
            loads: self.options.loads.clone(),
            displayed_case: self.options.displayed_case.clone(),
            camera: self.model.camera().get(),
            visible: self.options.visible,
        }
    }
}
