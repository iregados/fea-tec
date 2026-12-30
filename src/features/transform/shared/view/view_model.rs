use futures_signals::signal::{Mutable, ReadOnlyMutable};

use crate::features::transform::divide;
use crate::features::transform::domain::{self, Operation, Translation, TranslationMethod};

pub(in crate::features::transform) struct Form {
    pub(in crate::features::transform) translation_method: TranslationMethod,
    pub(in crate::features::transform) base: Option<[f64; 3]>,
    pub(in crate::features::transform) fields: [String; 3],
    pub(in crate::features::transform) count: String,
    pub(in crate::features::transform) error: Option<&'static str>,
}

impl Default for Form {
    fn default() -> Self {
        Self {
            translation_method: TranslationMethod::Delta,
            base: None,
            fields: Default::default(),
            count: "1".into(),
            error: None,
        }
    }
}

#[derive(Default)]
pub(crate) struct ViewModel {
    translation: Mutable<Form>,
    pub(in crate::features::transform) division: divide::ViewModel,
}

impl ViewModel {
    pub(crate) fn changes(&self) -> impl futures_signals::signal::Signal<Item = ()> + use<> {
        futures_signals::map_ref! {
            let _translation = self.translation.signal_ref(|_| ()),
            let _division = self.division.changes() => ()
        }
    }

    pub(in crate::features::transform) fn form(&self) -> ReadOnlyMutable<Form> {
        self.translation.read_only()
    }

    pub(in crate::features::transform) fn choose_translation_method(&self, method: TranslationMethod, has_selection: bool) {
        let mut form = self.translation.lock_mut();
        if method == TranslationMethod::Points && !has_selection {
            form.error = Some("Select nodes, frames, or shells first.");
            return;
        }
        if form.translation_method != method {
            form.translation_method = method;
            form.base = None;
        }
        form.error = None;
    }

    pub(crate) fn is_picking(&self, has_selection: bool) -> bool {
        has_selection && self.translation.lock_ref().translation_method == TranslationMethod::Points
    }

    pub(crate) fn clear_base(&self) {
        let mut form = self.translation.lock_mut();
        form.base = None;
        form.error = None;
    }

    pub(crate) fn selection_changed(&self, has_selection: bool) {
        self.division.clear_error();
        let mut form = self.translation.lock_mut();
        if !has_selection && form.translation_method == TranslationMethod::Points {
            form.translation_method = TranslationMethod::Delta;
            form.base = None;
        }
        form.error = None;
    }

    pub(crate) fn reset(&self) {
        self.translation.set(Form::default());
        self.division.reset();
    }

    pub(in crate::features::transform) fn edit(&self, axis: usize, value: String) {
        let mut form = self.translation.lock_mut();
        form.base = None;
        form.fields[axis] = value;
        form.error = None;
    }

    pub(in crate::features::transform) fn count(&self, value: String) {
        let mut form = self.translation.lock_mut();
        form.count = value;
        form.error = None;
    }

    pub(crate) fn preview(&self, point: Option<[f64; 3]>, has_selection: bool) -> Option<[f64; 3]> {
        if !has_selection {
            return None;
        }
        let form = self.translation.lock_ref();
        let delta = match form.translation_method {
            TranslationMethod::Delta => domain::displacement(&form.fields).ok()?,
            TranslationMethod::Points => domain::between(form.base?, point?),
        };
        (delta != [0.0; 3] && delta.iter().all(|&v| (v as f32).is_finite())).then_some(delta)
    }

    pub(crate) fn pick(
        &self,
        op: Operation,
        point: Option<[f64; 3]>,
        apply: impl FnOnce(Translation, [f64; 3]) -> Result<(), &'static str>,
    ) {
        let Some(point) = point else {
            self.translation.lock_mut().error = Some("Snap to a node, orbit the view or enter a displacement.");
            return;
        };
        let base = self.translation.lock_ref().base;
        if let Some(base) = base {
            self.submit(op, Ok(domain::between(base, point)), apply);
        } else {
            let mut form = self.translation.lock_mut();
            form.base = Some(point);
            form.error = None;
        }
    }

    pub(in crate::features::transform) fn submit_fields(
        &self,
        op: Operation,
        apply: impl FnOnce(Translation, [f64; 3]) -> Result<(), &'static str>,
    ) {
        let delta = domain::displacement(&self.translation.lock_ref().fields);
        self.submit(op, delta, apply);
    }

    fn submit(
        &self,
        op: Operation,
        delta: Result<[f64; 3], &'static str>,
        apply: impl FnOnce(Translation, [f64; 3]) -> Result<(), &'static str>,
    ) {
        let action = op.action(&self.translation.lock_ref().count);
        let result = action.and_then(|action| apply(action, delta?));
        self.translation.lock_mut().error = result.err();
    }
}
