use super::super::{Division, Method};

pub(crate) struct Form {
    pub(crate) method: Method,
    pub(crate) division: String,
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
pub(in crate::features::transform) struct ViewModel(Form);

impl ViewModel {
    pub(in crate::features::transform) fn reset(&mut self) {
        self.0 = Form::default();
    }

    pub(in crate::features::transform) fn clear_error(&mut self) {
        self.0.error = None;
    }

    pub(in crate::features::transform) fn choose_method(&mut self, method: Method) {
        if self.0.method != method {
            self.0.method = method;
            self.0.division = method.initial().into();
            self.0.error = None;
        }
    }

    pub(in crate::features::transform) fn edit_division(&mut self, value: String) {
        self.0.division = value;
        self.0.error = None;
    }

    pub(in crate::features::transform) fn divide(&mut self, apply: impl FnOnce(Division) -> Result<(), &'static str>) {
        let request = crate::core::domain::form_validate::transform::parse_division(
            self.0.method,
            &self.0.division,
        );
        let result = request.and_then(apply);
        self.0.error = result.err();
    }

    pub(crate) fn form(&self) -> &Form {
        &self.0
    }
}
