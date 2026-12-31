use crate::features::transform::divide;
use crate::core::domain::form_validate::transform::displacement;
use crate::core::domain::transform::{self, Translation};
use crate::features::transform::domain::{Operation, TranslationMethod};

#[derive(Clone)]
pub(crate) enum Message {
    ChooseTranslationMethod(TranslationMethod),
    EditField(usize, String),
    EditCount(String),
    SubmitFields(Operation),
    ChooseDivideMethod(divide::Method),
    EditDivision(String),
    SubmitDivide,
}

pub(crate) struct Form {
    pub(in crate::features::transform) translation_method: TranslationMethod,
    pub(in crate::features::transform) base: Option<[f64; 3]>,
    pub(crate) fields: [String; 3],
    pub(crate) count: String,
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
    translation: Form,
    pub(in crate::features::transform) division: divide::ViewModel,
}

impl ViewModel {
    pub(crate) fn form(&self) -> &Form {
        &self.translation
    }

    pub(crate) fn choose_translation_method(
        &mut self,
        method: TranslationMethod,
        has_selection: bool,
    ) {
        if method == TranslationMethod::Points && !has_selection {
            self.translation.error = Some("Select nodes, frames, or shells first.");
            return;
        }
        if self.translation.translation_method != method {
            self.translation.translation_method = method;
            self.translation.base = None;
        }
        self.translation.error = None;
    }

    pub(crate) fn is_picking(&self, has_selection: bool) -> bool {
        has_selection && self.translation.translation_method == TranslationMethod::Points
    }

    pub(crate) fn clear_base(&mut self) {
        self.translation.base = None;
        self.translation.error = None;
    }

    pub(crate) fn selection_changed(&mut self, has_selection: bool) {
        self.division.clear_error();
        if !has_selection && self.translation.translation_method == TranslationMethod::Points {
            self.translation.translation_method = TranslationMethod::Delta;
            self.translation.base = None;
        }
        self.translation.error = None;
    }

    pub(crate) fn reset(&mut self) {
        self.translation = Form::default();
        self.division.reset();
    }

    pub(crate) fn edit(&mut self, axis: usize, value: String) {
        self.translation.base = None;
        self.translation.fields[axis] = value;
        self.translation.error = None;
    }

    pub(crate) fn count(&mut self, value: String) {
        self.translation.count = value;
        self.translation.error = None;
    }

    pub(crate) fn preview(&self, point: Option<[f64; 3]>, has_selection: bool) -> Option<[f64; 3]> {
        if !has_selection {
            return None;
        }
        let delta = match self.translation.translation_method {
            TranslationMethod::Delta => displacement(&self.translation.fields).ok()?,
            TranslationMethod::Points => transform::between(self.translation.base?, point?),
        };
        (delta != [0.0; 3] && delta.iter().all(|&v| (v as f32).is_finite())).then_some(delta)
    }

    pub(crate) fn pick(
        &mut self,
        op: Operation,
        point: Option<[f64; 3]>,
        apply: impl FnOnce(Translation, [f64; 3]) -> Result<(), &'static str>,
    ) {
        let Some(point) = point else {
            self.translation.error = Some("Snap to a node, orbit the view or enter a displacement.");
            return;
        };
        if let Some(base) = self.translation.base {
            self.submit(op, Ok(transform::between(base, point)), apply);
        } else {
            self.translation.base = Some(point);
            self.translation.error = None;
        }
    }

    pub(crate) fn submit_fields(
        &mut self,
        op: Operation,
        apply: impl FnOnce(Translation, [f64; 3]) -> Result<(), &'static str>,
    ) {
        let delta = displacement(&self.translation.fields);
        self.submit(op, delta, apply);
    }

    pub(crate) fn choose_divide_method(&mut self, method: divide::Method) {
        self.division.choose_method(method);
    }

    pub(crate) fn edit_division(&mut self, value: String) {
        self.division.edit_division(value);
    }

    pub(crate) fn submit_divide(
        &mut self,
        apply: impl FnOnce(divide::Division) -> Result<(), &'static str>,
    ) {
        self.division.divide(apply);
    }

    fn submit(
        &mut self,
        op: Operation,
        delta: Result<[f64; 3], &'static str>,
        apply: impl FnOnce(Translation, [f64; 3]) -> Result<(), &'static str>,
    ) {
        let action = op.action(&self.translation.count);
        let result = action.and_then(|action| apply(action, delta?));
        self.translation.error = result.err();
    }
}
