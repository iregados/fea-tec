use crate::app::state::DivideSelection;
use crate::edit::model_ops::{DivideMethod, preview_division};
use crate::features::transform::domain::TranslationMethod;

#[derive(Clone)]
pub(crate) enum Message {
    ChooseTranslationMethod(TranslationMethod),
    EditDisplacementAxis(usize, String),
    EditCopyCount(String),
    SubmitTranslation,
    ChooseDivideMethod(DivideMethod),
    EditDivision(String),
    SubmitDivision,
}

pub(crate) struct TranslationForm {
    pub(in crate::features::transform) translation_method: TranslationMethod,
    pub(crate) base: Option<[f64; 3]>,
    pub(crate) fields: [String; 3],
    pub(crate) count: String,
    pub(in crate::features::transform) error: Option<&'static str>,
}

impl Default for TranslationForm {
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

pub(crate) struct DivideForm {
    pub(crate) method: DivideMethod,
    pub(crate) division: String,
    pub(in crate::features::transform) error: Option<&'static str>,
}

impl Default for DivideForm {
    fn default() -> Self {
        let method = DivideMethod::Parts;
        Self {
            method,
            division: method.default_input().into(),
            error: None,
        }
    }
}

#[derive(Default)]
pub(crate) struct ViewModel {
    translation: TranslationForm,
    division: DivideForm,
}

impl ViewModel {
    /// Returns the current translation form state.
    pub(crate) fn translation_form(&self) -> &TranslationForm {
        &self.translation
    }

    /// Returns the current division form state.
    pub(crate) fn divide_form(&self) -> &DivideForm {
        &self.division
    }

    /// Switches the translation method if the selection allows it.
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

    /// Returns true when the user is picking origin/destination points in the viewport.
    pub(crate) fn is_picking_points(&self) -> bool {
        self.translation.translation_method == TranslationMethod::Points
    }

    /// Clears the picked origin point and any translation error.
    pub(crate) fn clear_base_point(&mut self) {
        self.translation.base = None;
        self.translation.error = None;
    }

    /// Resets point-picking and clears errors when the selection changes.
    pub(crate) fn on_selection_changed(&mut self, has_selection: bool) {
        self.division.error = None;
        if !has_selection && self.translation.translation_method == TranslationMethod::Points {
            self.translation.translation_method = TranslationMethod::Delta;
            self.translation.base = None;
        }
        self.translation.error = None;
    }

    /// Resets both translation and division forms to their defaults.
    pub(crate) fn reset_forms(&mut self) {
        self.translation = TranslationForm::default();
        self.division = DivideForm::default();
    }

    /// Updates a single displacement axis field and clears any translation error.
    pub(crate) fn edit_displacement_axis(&mut self, axis: usize, value: String) {
        self.translation.fields[axis] = value;
        self.translation.error = None;
    }

    /// Updates the copy count field and clears any translation error.
    pub(crate) fn edit_copy_count(&mut self, value: String) {
        self.translation.count = value;
        self.translation.error = None;
    }

    /// Sets the picked origin point and clears any translation error.
    pub(crate) fn set_base_point(&mut self, point: [f64; 3]) {
        self.translation.base = Some(point);
        self.translation.error = None;
    }

    /// Records a validation or submission error on the translation form.
    pub(crate) fn set_translation_error(&mut self, error: &'static str) {
        self.translation.error = Some(error);
    }

    /// Switches the division method and resets the division input to its default.
    pub(crate) fn choose_divide_method(&mut self, method: DivideMethod) {
        if self.division.method != method {
            self.division.method = method;
            self.division.division = method.default_input().into();
            self.division.error = None;
        }
    }

    /// Updates the division input field and clears any division error.
    pub(crate) fn edit_division(&mut self, value: String) {
        self.division.division = value;
        self.division.error = None;
    }

    /// Records a validation or submission error on the division form.
    pub(crate) fn set_divide_error(&mut self, error: &'static str) {
        self.division.error = Some(error);
    }

    /// Returns a formatted division preview when the form has no error.
    pub(in crate::features::transform) fn divide_preview(
        &self,
        selection: &DivideSelection,
    ) -> Option<String> {
        if self.division.error.is_some() {
            return None;
        }
        preview_division(self.division.method, &self.division.division, selection)
    }
}
