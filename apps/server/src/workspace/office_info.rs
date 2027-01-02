use serde::Deserialize;

use super::update_config::UpdateConfig;

/// What an office home says about its office itself: its name, and the GitHub login of its owner, the
/// one person who may enter.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct OfficeInfo {
    pub name: Option<String>,
    pub owner: Option<String>,
    pub update: Option<UpdateConfig>,
}
