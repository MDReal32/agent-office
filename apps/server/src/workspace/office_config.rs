use indexmap::IndexMap;
use serde::Deserialize;

use super::assistant_config::AssistantConfig;
use super::company_config::CompanyConfig;
use super::coordinator_config::CoordinatorConfig;
use super::default_agents_path::default_agents_path;
use super::home_repository_config::HomeRepositoryConfig;
use super::multirepo_config::MultirepoConfig;
use super::office_info::OfficeInfo;
use super::sign_in_config::SignInConfig;
use super::work_config::WorkConfig;
use super::writer_config::WriterConfig;

/// How a workspace describes itself to the office, as `office.yml` writes it, its rooms and writers
/// in the file's order.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OfficeConfig {
    #[serde(default)]
    pub multirepo: Option<MultirepoConfig>,
    #[serde(default)]
    pub office: Option<OfficeInfo>,
    #[serde(default)]
    pub repos: IndexMap<String, HomeRepositoryConfig>,
    #[serde(default = "default_agents_path")]
    pub agents: String,
    pub coordinator: CoordinatorConfig,
    #[serde(default)]
    pub assistant: AssistantConfig,
    #[serde(default)]
    pub company: CompanyConfig,
    #[serde(default)]
    pub rooms: IndexMap<String, Vec<String>>,
    #[serde(default, rename = "sign-in")]
    pub sign_in: SignInConfig,
    #[serde(default)]
    pub writers: IndexMap<String, WriterConfig>,
    #[serde(default)]
    pub work: WorkConfig,
}

impl OfficeConfig {
    /// Whether a master coordinator talks with the owner. It belongs to the office and stands above the
    /// repositories' own coordinators, so with fewer than two of them a coordinator does it alone.
    pub fn needs_master(&self) -> bool {
        self.repos.len() > 1
    }

    /// Whether this is an office home's, which is about the office and names its repositories.
    pub fn is_of_home(&self) -> bool {
        self.office.is_some() || !self.repos.is_empty()
    }

    /// An office of which nothing but the coordinator is known.
    pub fn with_coordinator(coordinator: CoordinatorConfig) -> Self {
        Self {
            multirepo: None,
            office: None,
            repos: IndexMap::new(),
            agents: default_agents_path(),
            coordinator,
            assistant: AssistantConfig::default(),
            company: CompanyConfig::default(),
            rooms: IndexMap::new(),
            sign_in: SignInConfig::default(),
            writers: IndexMap::new(),
            work: WorkConfig::default(),
        }
    }
}
