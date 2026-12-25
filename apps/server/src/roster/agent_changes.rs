use serde::{Deserialize, Serialize};

use super::check_roster_person::check_roster_person;
use super::check_tools::check_tools;
use super::constants::{AGENT_DESCRIPTION_MAX_LENGTH, AGENT_INSTRUCTIONS_MAX_LENGTH, AGENT_NAME_MAX_LENGTH};
use super::is_roster_id::is_roster_id;
use crate::claude::effort_level::EffortLevel;
use crate::floor_plan::person::Person;
use crate::validation::is_blank::is_blank;
use crate::validation::require_at_most::require_at_most;
use crate::validation::validate::Validate;

/// An agent as the page edits it, without its id.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AgentChanges {
    pub description: String,
    pub department: Option<String>,
    pub model: Option<String>,
    pub backup_model: Option<String>,
    pub effort: Option<EffortLevel>,
    pub tools: Vec<String>,
    pub person: Option<Person>,
    pub instructions: String,
}

impl AgentChanges {
    /// The changes with the text the page may pad trimmed, as they are written.
    pub fn trimmed(self) -> Self {
        Self {
            description: self.description.trim().to_owned(),
            model: self.model.map(|model| model.trim().to_owned()),
            backup_model: self.backup_model.map(|model| model.trim().to_owned()),
            tools: self.tools.iter().map(|tool| tool.trim().to_owned()).collect(),
            person: self.person.map(|person| Person {
                name: person.name.trim().to_owned(),
                ..person
            }),
            ..self
        }
    }
}

impl Validate for AgentChanges {
    fn validate(&self) -> Result<(), String> {
        if is_blank(&self.description) {
            return Err("description: must not be empty".to_owned());
        }
        require_at_most("description", &self.description, AGENT_DESCRIPTION_MAX_LENGTH)?;
        if self
            .department
            .as_deref()
            .is_some_and(|department| !is_roster_id(department))
        {
            return Err("department: must be lowercase words joined by hyphens, at most 64 characters".to_owned());
        }
        for (field, model) in [("model", &self.model), ("backupModel", &self.backup_model)] {
            let Some(model) = model else { continue };
            if is_blank(model) {
                return Err(format!("{field}: must not be empty"));
            }
            require_at_most(field, model, AGENT_NAME_MAX_LENGTH)?;
        }
        if self.backup_model.is_some() && self.backup_model == self.model {
            return Err("backupModel: must be another model than model".to_owned());
        }
        check_tools(&self.tools)?;
        require_at_most("instructions", &self.instructions, AGENT_INSTRUCTIONS_MAX_LENGTH)?;

        self.person.as_ref().map_or(Ok(()), check_roster_person)
    }
}
