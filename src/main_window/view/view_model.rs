use std::hash::{Hash, Hasher};
use std::sync::Arc;

use futures_signals::signal::{Mutable, Signal, SignalExt};
use iced::{Subscription, Task, window};

use super::window_tasks::NativeWindow;
pub(crate) use super::window_tasks::WindowAction;
use super::{subscriptions, window_tasks};
use crate::core::theme::sizes;
pub(super) use crate::main_window::domain::PanelEdge;
use crate::main_window::{
    LayoutStorage,
    domain::{Bounds, Layout},
};

#[derive(Clone)]
pub(crate) struct ViewModel(Arc<State>);

struct State {
    storage: LayoutStorage,
    inner: Mutable<Inner>,
    dragging: Mutable<Option<PanelEdge>>,
}

struct Inner {
    layout: Layout,
    window: NativeWindow,
}

impl Inner {
    fn panel_widths(&self) -> (f32, f32) {
        self.layout.panel_widths(self.window.size().0)
    }
}

impl Hash for ViewModel {
    fn hash<H: Hasher>(&self, state: &mut H) {
        Arc::as_ptr(&self.0).hash(state);
    }
}

impl ViewModel {
    pub(crate) fn restore(
        storage: LayoutStorage,
        notifications: &crate::core::notification::ViewModel,
    ) -> Self {
        let layout = (storage.load)().unwrap_or_else(|error| {
            if error.kind() != std::io::ErrorKind::NotFound {
                eprintln!("Could not restore window settings: {error}");
                notifications.notify(
                    "Could not restore window settings. Using the default layout.",
                );
            }
            Layout::default()
        });
        Self(Arc::new(State {
            storage,
            inner: Mutable::new(Inner {
                layout,
                window: NativeWindow::new(layout.bounds()),
            }),
            dragging: Mutable::new(None),
        }))
    }

    pub(super) fn save_layout(&self, layout: Layout) -> std::io::Result<()> {
        (self.0.storage.save)(layout)
    }

    pub(crate) fn settings(&self) -> window::Settings {
        window_tasks::settings(self.0.inner.lock_ref().layout)
    }

    pub(crate) fn changes(&self) -> impl Signal<Item = ()> + use<> {
        let layout = self
            .0
            .inner
            .signal_ref(|inner| {
                (
                    inner.layout.tree_open,
                    inner.panel_widths(),
                    inner.window.size().1,
                )
            })
            .dedupe();
        futures_signals::map_ref! {
            let _layout = layout,
            let _dragging = self.0.dragging.signal() => ()
        }
    }

    pub(crate) fn height(&self) -> f32 {
        self.0.inner.lock_ref().window.size().1
    }

    pub(crate) fn tree_open(&self) -> bool {
        self.0.inner.lock_ref().layout.tree_open
    }

    pub(super) fn tree_width(&self) -> f32 {
        self.0.inner.lock_ref().panel_widths().0
    }

    pub(super) fn properties_width(&self) -> f32 {
        self.0.inner.lock_ref().panel_widths().1
    }

    pub(crate) fn toggle_tree(&self) {
        self.0.inner.lock_mut().layout.tree_open ^= true;
    }

    pub(super) fn set_dragging(&self, edge: Option<PanelEdge>) {
        self.0.dragging.set_neq(edge);
    }

    pub(crate) fn subscription(&self, allow_close: bool) -> Subscription<()> {
        subscriptions::listen(self, self.0.dragging.get().is_some(), allow_close)
    }

    pub(super) fn drag_panel(&self, x: f32) {
        let Some(edge) = self.0.dragging.get() else {
            return;
        };
        let mut inner = self.0.inner.lock_mut();
        let window_width = inner.window.size().0;
        let width = match edge {
            PanelEdge::Tree => x - sizes::ACTION_TOOLBAR_WIDTH,
            PanelEdge::Properties => window_width - x,
        };
        inner.layout.resize_panel(edge, width, window_width);
    }

    pub(super) fn observe(&self, id: window::Id, event: window::Event) {
        self.0.inner.lock_mut().window.observe(id, event);
    }

    pub(crate) fn request(&self, action: WindowAction) {
        self.0.inner.lock_mut().window.request(action);
    }

    pub(crate) fn resize(&self, direction: window::Direction) {
        self.request(WindowAction::Resize(direction));
    }

    pub(crate) fn task(&self) -> Task<()> {
        self.0.inner.lock_mut().window.task(self)
    }

    pub(super) fn close(&self, id: window::Id) -> Task<()> {
        self.0.inner.lock_mut().window.close(id, self)
    }

    pub(super) fn capture_layout(&self, bounds: Bounds, maximized: Option<bool>) -> Layout {
        let mut inner = self.0.inner.lock_mut();
        if let Some(maximized) = maximized {
            inner.layout.remember_bounds(bounds, maximized);
        }
        inner.layout
    }
}
