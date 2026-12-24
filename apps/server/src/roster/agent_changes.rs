use serde::{Deserialize, Serialize};

use super::check_roster_person::check_roster_person;
use super::is_roster_id::is_roster_id;
use crate::floor_plan::person::Person;
use crate::validation::validate::Validate;

/// An agent as the page edits it, without its id.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AgentChanges {
    pub description: String,
    pub department: Option<String>,
    pub model: Option<String>,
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
        if self.description.trim().is_empty() {
            return Err("description: must not be empty".to_owned());
        }
        if self
            .department
            .as_deref()
            .is_some_and(|department| !is_roster_id(department))
        {
            return Err("department: must be lowercase words joined by hyphens, at most 64 characters".to_owned());
        }
        if self.model.as_deref().is_some_and(|model| model.trim().is_empty()) {
            return Err("model: must not be empty".to_owned());
        }
        if self.tools.iter().any(|tool| tool.trim().is_empty()) {
            return Err("tools: a tool must be named".to_owned());
        }

        self.person.as_ref().map_or(Ok(()), check_roster_person)
    }
}
