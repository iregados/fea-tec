use futures_signals::signal::{Mutable, ReadOnlyMutable};

use super::super::{Division, Method};

pub(super) struct Form {
    pub(super) method: Method,
    pub(super) division: String,
    pub(super) error: Option<&'static str>,
}

impl Default for Form {
    fn default() -> Self {
        let method = Method::Parts;
        Self {
            method,
            division: method.initial().into(),
            error: None,
        }
    }
}

#[derive(Default)]
pub(in crate::features::transform) struct ViewModel(Mutable<Form>);

impl ViewModel {
    pub(in crate::features::transform) fn reset(&self) {
        self.0.set(Form::default());
    }

    pub(in crate::features::transform) fn clear_error(&self) {
        if self.0.lock_ref().error.is_some() {
            self.0.lock_mut().error = None;
        }
    }

    pub(super) fn choose_method(&self, method: Method) {
        let mut form = self.0.lock_mut();
        if form.method != method {
            form.method = method;
            form.division = method.initial().into();
            form.error = None;
        }
    }

    pub(super) fn edit_division(&self, value: String) {
        let mut form = self.0.lock_mut();
        form.division = value;
        form.error = None;
    }

    pub(super) fn divide(&self, apply: impl FnOnce(Division) -> Result<(), &'static str>) {
        let request = {
            let form = self.0.lock_ref();
            form.method.parse(&form.division)
        };
        let result = request.and_then(apply);
        self.0.lock_mut().error = result.err();
    }

    pub(in crate::features::transform) fn changes(&self) -> impl futures_signals::signal::Signal<Item = ()> + use<> {
        self.0.signal_ref(|_| ())
    }

    pub(super) fn form(&self) -> ReadOnlyMutable<Form> {
        self.0.read_only()
    }
}
