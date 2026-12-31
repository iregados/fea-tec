use crate::core::util::positive;
use crate::models::definitions::shell_section::ShellSection;

pub(crate) fn validate_shell_section(section: &ShellSection) -> Result<(), &'static str> {
    if section.id.0 == 0 {
        return Err("Invalid shell section ID.");
    }
    if section.name.trim().is_empty() {
        return Err("Enter a shell section name.");
    }
    positive(section.thickness, "Enter a finite positive thickness in metres.")
}
