use serde::{Deserialize, Serialize};

use super::agent_changes::AgentChanges;
use super::is_roster_id::is_roster_id;
use crate::claude::effort_level::EffortLevel;
use crate::floor_plan::person::Person;
use crate::validation::validate::Validate;

/// An agent as the page shows and edits it: its file's name and settings, and its instructions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RosterAgent {
    pub id: String,
    pub description: String,
    pub department: Option<String>,
    pub model: Option<String>,
    pub backup_model: Option<String>,
    pub effort: Option<EffortLevel>,
    pub tools: Vec<String>,
    pub person: Option<Person>,
    pub instructions: String,
}

impl RosterAgent {
    pub fn with_changes(id: String, changes: AgentChanges) -> Self {
        Self {
            id,
            description: changes.description,
            department: changes.department,
            model: changes.model,
            backup_model: changes.backup_model,
            effort: changes.effort,
            tools: changes.tools,
            person: changes.person,
            instructions: changes.instructions,
        }
    }

    pub fn changes(&self) -> AgentChanges {
        AgentChanges {
            description: self.description.clone(),
            department: self.department.clone(),
            model: self.model.clone(),
            backup_model: self.backup_model.clone(),
            effort: self.effort,
            tools: self.tools.clone(),
            person: self.person.clone(),
            instructions: self.instructions.clone(),
        }
    }
}

impl Validate for RosterAgent {
    fn validate(&self) -> Result<(), String> {
        if !is_roster_id(&self.id) {
            return Err("id: must be lowercase words joined by hyphens, at most 64 characters".to_owned());
        }

        self.changes().validate()
    }
}
