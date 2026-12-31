use crate::core::domain::validation::util::validate_shell_section;
use crate::models::definitions::shell_section::{ShellSection, ShellSectionId};

/// Parses the editor's thickness in metres.
pub(crate) fn parse_shell_section(
    id: ShellSectionId,
    name: &str,
    thickness: &str,
) -> Result<ShellSection, &'static str> {
    let section = ShellSection {
        id,
        name: name.trim().to_owned(),
        thickness: thickness
            .trim()
            .parse()
            .map_err(|_| "Enter the shell thickness in metres.")?,
    };
    validate_shell_section(&section)?;
    Ok(section)
}
