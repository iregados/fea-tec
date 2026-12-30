use futures_signals::signal::{Mutable, ReadOnlyMutable, Signal};

use super::super::domain::Popover;
use crate::models::load::LoadCaseId;
use crate::models::visibility::Visibility;

#[derive(Default)]
pub(crate) struct ViewModel {
    popover: Mutable<Option<Popover>>,
    visibility: Mutable<Visibility>,
    displayed_case: Mutable<Option<LoadCaseId>>,
    collapsed: Mutable<[bool; 4]>,
}

impl ViewModel {
    pub(crate) fn changes(&self) -> impl Signal<Item = ()> + use<> {
        futures_signals::map_ref! {
            let _popover = self.popover.signal(),
            let _visibility = self.visibility.signal(),
            let _case = self.displayed_case.signal_ref(|_| ()),
            let _collapsed = self.collapsed.signal() => ()
        }
    }

    pub(super) fn popover(&self) -> Option<Popover> {
        self.popover.get()
    }

    pub(super) fn toggle_popover(&self, target: Popover) {
        let next = (self.popover.get() != Some(target)).then_some(target);
        self.popover.set_neq(next);
    }

    pub(crate) fn close(&self) {
        self.popover.set_neq(None);
    }

    pub(crate) fn visibility(&self, loads: bool) -> Visibility {
        Visibility { loads, ..self.visibility.get() }
    }

    pub(super) fn set_visibility(&self, value: Visibility) {
        // The shell owns load visibility. Only persist local display preferences.
        self.visibility.set_neq(Visibility { loads: false, ..value });
    }

    pub(crate) fn displayed_case(&self) -> ReadOnlyMutable<Option<LoadCaseId>> {
        self.displayed_case.read_only()
    }

    pub(super) fn display_case(&self, id: LoadCaseId) {
        self.displayed_case.set_neq(Some(id));
    }

    pub(super) fn collapsed(&self, index: usize) -> bool {
        self.collapsed.get()[index]
    }

    pub(super) fn fold(&self, index: usize) {
        self.collapsed.lock_mut()[index] ^= true;
    }

    pub(crate) fn reset_for_model(&self) {
        self.displayed_case.set_neq(None);
        self.popover.set_neq(None);
    }

    pub(crate) fn retain_load_cases(&self, ids: &[LoadCaseId]) {
        let mut displayed = self.displayed_case.lock_mut();
        if let Some(id) = *displayed && !ids.contains(&id) {
            *displayed = None;
        }
    }
}
