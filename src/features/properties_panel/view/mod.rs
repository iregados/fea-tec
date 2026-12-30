mod components;
mod view_model;

pub(crate) use components::{Creation, PropertiesInput, view};
use crate::core::DefinitionAction;
pub(crate) use view_model::{LoadEdit, PropertyPatch, RestraintEdit, ViewModel};
