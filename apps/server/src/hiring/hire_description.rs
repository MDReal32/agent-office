use serde::Deserialize;

use super::constants::{BRANCH_NAME_MAX_LENGTH, PULL_REQUEST_TITLE_MAX_LENGTH};
use super::is_branch_name::is_branch_name;
use crate::validation::require_at_most::require_at_most;
use crate::validation::require_filled::require_filled;
use crate::validation::validate::Validate;

/// HR's words for a hire: its branch, its commit, its pull request and what HR says in the chat.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct HireDescription {
    pub branch: String,
    pub commit_message: String,
    pub title: String,
    pub body: String,
    pub announcement: String,
}

impl HireDescription {
    pub fn trimmed(self) -> Self {
        Self {
            branch: self.branch,
            commit_message: self.commit_message.trim().to_owned(),
            title: self.title.trim().to_owned(),
            body: self.body.trim().to_owned(),
            announcement: self.announcement.trim().to_owned(),
        }
    }
}

impl Validate for HireDescription {
    fn validate(&self) -> Result<(), String> {
        if !is_branch_name(&self.branch) {
            return Err(format!("branch: {} is no branch name the office accepts", self.branch));
        }
        require_at_most("branch", &self.branch, BRANCH_NAME_MAX_LENGTH)?;
        require_filled("commitMessage", self.commit_message.trim())?;
        require_filled("title", self.title.trim())?;
        require_at_most("title", self.title.trim(), PULL_REQUEST_TITLE_MAX_LENGTH)?;
        require_filled("body", self.body.trim())?;

        require_filled("announcement", self.announcement.trim())
    }
}
