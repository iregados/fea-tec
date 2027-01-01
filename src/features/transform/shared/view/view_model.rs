use crate::features::transform::divide;
use crate::features::transform::domain::TranslationMethod;

#[derive(Clone)]
pub(crate) enum Message {
    ChooseTranslationMethod(TranslationMethod),
    EditField(usize, String),
    EditCount(String),
    SubmitFields,
    ChooseDivideMethod(divide::Method),
    EditDivision(String),
    SubmitDivide,
}

pub(crate) struct Form {
    pub(in crate::features::transform) translation_method: TranslationMethod,
    pub(crate) base: Option<[f64; 3]>,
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

    pub(crate) fn is_picking(&self) -> bool {
        self.translation.translation_method == TranslationMethod::Points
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

    pub(crate) fn set_base(&mut self, point: [f64; 3]) {
        self.translation.base = Some(point);
        self.translation.error = None;
    }

    pub(crate) fn set_error(&mut self, error: &'static str) {
        self.translation.error = Some(error);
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
}
