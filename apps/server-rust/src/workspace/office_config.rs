use std::collections::BTreeMap;

use serde::Deserialize;

use super::assistant_config::AssistantConfig;
use super::coordinator_config::CoordinatorConfig;
use super::default_agents_path::default_agents_path;
use super::sign_in_config::SignInConfig;
use super::writer_config::WriterConfig;

/// How a workspace describes itself to the office, as `office.yml` writes it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OfficeConfig {
    #[serde(default = "default_agents_path")]
    pub agents: String,
    pub coordinator: CoordinatorConfig,
    #[serde(default)]
    pub assistant: AssistantConfig,
    #[serde(default)]
    pub rooms: BTreeMap<String, Vec<String>>,
    #[serde(default, rename = "sign-in")]
    pub sign_in: SignInConfig,
    #[serde(default)]
    pub writers: BTreeMap<String, WriterConfig>,
}
