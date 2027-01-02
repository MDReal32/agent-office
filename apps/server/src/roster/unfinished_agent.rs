use serde::{Deserialize, Serialize};

use super::constants::{AGENT_INSTRUCTIONS_MAX_LENGTH, AGENT_NAME_MAX_LENGTH, AGENT_TOOLS_MAX};
use super::unfinished_person::UnfinishedPerson;
use crate::claude::effort_level::EffortLevel;
use crate::validation::require_at_most::require_at_most;
use crate::validation::validate::Validate;

/// An agent as the page's form holds it, which may still be half filled in: it is only shown to
/// Claude, never saved, so its fields are checked for their kind and size but not their content.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UnfinishedAgent {
    pub id: String,
    pub description: String,
    pub department: Option<String>,
    pub model: Option<String>,
    pub backup_model: Option<String>,
    pub effort: Option<EffortLevel>,
    pub tools: Vec<String>,
    pub person: Option<UnfinishedPerson>,
    pub instructions: String,
}

impl Validate for UnfinishedAgent {
    fn validate(&self) -> Result<(), String> {
        let check_optional = |field: &str, value: &Option<String>| {
            value
                .as_deref()
                .map_or(Ok(()), |value| require_at_most(field, value, AGENT_NAME_MAX_LENGTH))
        };
        require_at_most("id", &self.id, AGENT_NAME_MAX_LENGTH)?;
        require_at_most("description", &self.description, AGENT_INSTRUCTIONS_MAX_LENGTH)?;
        check_optional("department", &self.department)?;
        check_optional("model", &self.model)?;
        check_optional("backupModel", &self.backup_model)?;
        require_at_most("instructions", &self.instructions, AGENT_INSTRUCTIONS_MAX_LENGTH)?;
        if self.tools.len() > AGENT_TOOLS_MAX {
            return Err(format!("tools: must be at most {AGENT_TOOLS_MAX}"));
        }
        self.tools
            .iter()
            .try_for_each(|tool| require_at_most("tools", tool, AGENT_NAME_MAX_LENGTH))?;

        self.person.as_ref().map_or(Ok(()), Validate::validate)
    }
}
