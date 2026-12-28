use serde::Deserialize;

use super::study_scope::StudyScope;
use crate::validation::validate::Validate;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StudyRequest {
    pub scope: StudyScope,
}

impl Validate for StudyRequest {
    fn validate(&self) -> Result<(), String> {
        Ok(())
    }
}
