use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use super::is_roster_id::is_roster_id;
use crate::validation::validate::Validate;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RosterRoom {
    pub id: String,
    pub departments: Vec<String>,
}

impl Validate for RosterRoom {
    fn validate(&self) -> Result<(), String> {
        if !is_roster_id(&self.id) || !self.departments.iter().all(|department| is_roster_id(department)) {
            return Err(
                "a room and its departments are named by lowercase words joined by hyphens, at most 64 characters"
                    .to_owned(),
            );
        }
        if self.departments.iter().collect::<HashSet<_>>().len() != self.departments.len() {
            return Err("a department is listed twice".to_owned());
        }

        Ok(())
    }
}
