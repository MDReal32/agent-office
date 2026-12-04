use super::constants::{AGENT_ENVIRONMENT_NAMES, AGENT_ENVIRONMENT_PREFIXES};

/// Compared in upper case, since Windows treats `Path` and `PATH` as the same variable.
pub fn is_passed_to_agents(variable_name: &str) -> bool {
    let upper_name = variable_name.to_uppercase();

    AGENT_ENVIRONMENT_NAMES.contains(&upper_name.as_str())
        || AGENT_ENVIRONMENT_PREFIXES
            .iter()
            .any(|prefix| upper_name.starts_with(prefix))
}
