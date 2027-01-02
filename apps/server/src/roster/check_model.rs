use super::constants::AGENT_NAME_MAX_LENGTH;
use crate::validation::is_blank::is_blank;
use crate::validation::require_at_most::require_at_most;

/// Refuses a model that can't be a name: Claude Code gets it as an argument, where one that starts
/// with a hyphen could pass for an option.
pub fn check_model(field: &str, model: &str) -> Result<(), String> {
    if is_blank(model) {
        return Err(format!("{field}: must not be empty"));
    }
    let name = model.trim();
    if name.starts_with('-') || name.chars().any(char::is_control) {
        return Err(format!("{field}: must be a model's name"));
    }

    require_at_most(field, model, AGENT_NAME_MAX_LENGTH)
}
