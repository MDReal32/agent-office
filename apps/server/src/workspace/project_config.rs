use std::collections::BTreeMap;

use serde::Deserialize;

use super::alpha_config::AlphaConfig;
use super::app_config::AppConfig;
use super::mobile_config::MobileConfig;
use super::production_config::ProductionConfig;
use super::program_server_config::ProgramServerConfig;
use super::task_platform_config::TaskPlatformConfig;
use super::worktree_mode::WorktreeMode;

/// A repository the office works on by itself.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
pub struct ProjectConfig {
    /// The project's checkout, relative to the workspace's root. The office only reads where it is
    /// cloned from and never works in it. Without one, see `find_project_directory`.
    pub directory: Option<String>,
    pub also_called: Vec<String>,
    /// The branch only the owner merges to; the remote's default branch without one.
    pub base_branch: Option<String>,
    pub integration_branch: String,
    pub worktrees: Option<WorktreeMode>,
    pub brain: String,
    /// The folders and files of the tester's tests, which a builder can't change.
    pub qa_tests: Vec<String>,
    /// The folder of the short pages on the parts of the code, relative to a clone's root.
    pub code_pages: String,
    pub app: Option<AppConfig>,
    /// The hosts an agent's commands may reach, such as the package registry.
    pub domains: Vec<String>,
    /// Variables every agent's commands get, none of them a secret.
    pub environment: BTreeMap<String, String>,
    pub browser: ProgramServerConfig,
    pub alpha: Option<AlphaConfig>,
    pub mobile: Option<MobileConfig>,
    pub production: Option<ProductionConfig>,
    pub tasks: Option<TaskPlatformConfig>,
    /// Lets a project that has no alpha be released on the local test alone, and the release says so.
    pub release_without_alpha: bool,
}

impl Default for ProjectConfig {
    fn default() -> Self {
        Self {
            directory: None,
            also_called: Vec::new(),
            base_branch: None,
            integration_branch: "agent-office/integration".to_owned(),
            worktrees: None,
            brain: ".claude/office/project-brain.md".to_owned(),
            qa_tests: vec!["e2e".to_owned()],
            code_pages: "docs/code".to_owned(),
            app: None,
            domains: Vec::new(),
            environment: BTreeMap::new(),
            browser: ProgramServerConfig::playwright(),
            alpha: None,
            mobile: None,
            production: None,
            tasks: None,
            release_without_alpha: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ProjectConfig;

    #[test]
    fn takes_the_folder_of_the_pages_of_the_code() {
        let config: ProjectConfig = serde_norway::from_str("code-pages: notes/parts").unwrap();

        assert_eq!(config.code_pages, "notes/parts");
    }

    #[test]
    fn keeps_the_pages_of_the_code_in_docs_code_without_the_setting() {
        let config: ProjectConfig = serde_norway::from_str("brain: notes/brain.md").unwrap();

        assert_eq!(config.code_pages, "docs/code");
    }

    #[test]
    fn still_refuses_a_setting_it_does_not_know() {
        let error = serde_norway::from_str::<ProjectConfig>("code-pages: docs/code\ncode-page: docs/code").unwrap_err();

        assert!(error.to_string().contains("unknown field `code-page`"), "{error}");
    }
}
