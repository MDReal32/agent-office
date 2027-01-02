use std::path::Path;

use super::constants::{HOME_KEY, OFFICE_CONFIG_FILE, OFFICE_KEY};
use super::describe_config_error::describe_config_error;
use super::office_config::OfficeConfig;
use super::validate_office_config::validate_office_config;
use super::workspace_error::WorkspaceError;

/// Reads an `office.yml`, and refuses one that is missing or wrong, naming the first
/// wrong field.
pub fn load_office_config(config_file: &Path) -> Result<OfficeConfig, WorkspaceError> {
    let invalid = |problem: String| WorkspaceError::ConfigInvalid {
        config_file: config_file.to_path_buf(),
        problem,
    };
    let Ok(text) = std::fs::read_to_string(config_file) else {
        return Err(WorkspaceError::ConfigNotFound(config_file.to_path_buf()));
    };
    let document: serde_norway::Value =
        serde_norway::from_str(&text).map_err(|_| invalid("it is not valid YAML".to_owned()))?;
    let config: OfficeConfig = serde_path_to_error::deserialize(document).map_err(|error| {
        invalid(describe_config_error(
            &error.path().to_string(),
            &error.inner().to_string(),
        ))
    })?;
    if config_file.ends_with(OFFICE_CONFIG_FILE) {
        let homes_own = [
            (HOME_KEY, config.multirepo.is_some()),
            (OFFICE_KEY, config.office.is_some()),
            ("repos", !config.repos.is_empty()),
        ];
        if let Some((key, _)) = homes_own.into_iter().find(|(_, is_there)| *is_there) {
            return Err(invalid(format!("{key}: only the office.yml of an office home has it")));
        }
    }
    validate_office_config(&config).map_err(invalid)?;

    Ok(config)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use indexmap::IndexMap;
    use std::fs;

    use super::load_office_config;
    use crate::claude::effort_level::EffortLevel;
    use crate::workspace::assistant_config::AssistantConfig;
    use crate::workspace::company_config::CompanyConfig;
    use crate::workspace::constants::OFFICE_CONFIG_FILE;
    use crate::workspace::coordinator_config::CoordinatorConfig;
    use crate::workspace::office_config::OfficeConfig;
    use crate::workspace::owner_chat_config::OwnerChatConfig;
    use crate::workspace::project_config::ProjectConfig;
    use crate::workspace::quiet_hours::QuietHours;
    use crate::workspace::sign_in_config::SignInConfig;
    use crate::workspace::task_platform_config::TaskPlatformConfig;
    use crate::workspace::usage_thresholds::UsageThresholds;
    use crate::workspace::work_config::WorkConfig;
    use crate::workspace::workspace_error::WorkspaceError;
    use crate::workspace::writer_config::WriterConfig;

    const FULL_CONFIG: &str = "
agents: .claude/agents
coordinator:
  agent: pm-coordinator
  department: pm
  model: fable
  backup-model: opus
  effort: xhigh
  person: .claude/office/coordinator.md
  instructions: .claude/office/coordinator-instructions.md
assistant:
  person: .claude/office/assistant.md
company:
  name: Example
  country: AF
  market: Central Asia
  language: Dari
  currency: AFN
  time-zone: Asia/Kabul
  weekend: Friday
rooms:
  management: [pm, ba]
  lab: []
sign-in:
  github-org: example-org
writers:
  hr-policy:
    paths: [.claude/agents]
    programs: [git, gh]
    commands: [yarn nx run docs:check]
    clean-checkout: true
work:
  usage:
    no-new-tasks-from: 75
  release-time: '19:30'
  owner-chat:
    wait-for-more-seconds: 20
    quiet-hours: {from: '23:00', to: '08:00'}
  projects:
    shop:
      directory: ../shop
      also-called: [the shop]
      tasks:
        platform: clickup
        list: '901'
        done-status: done
      environment:
        API_URL: http://localhost:4001
";

    fn workspace_with(text: &str) -> tempfile::TempDir {
        let workspace = tempfile::tempdir().unwrap();
        let config = workspace.path().join(OFFICE_CONFIG_FILE);
        fs::create_dir_all(config.parent().unwrap()).unwrap();
        fs::write(config, text).unwrap();
        workspace
    }

    fn problem_of(text: &str) -> String {
        let workspace = workspace_with(text);
        match load_office_config(&workspace.path().join(OFFICE_CONFIG_FILE)).unwrap_err() {
            WorkspaceError::ConfigInvalid { problem, .. } => problem,
            other => panic!("expected an invalid config, got {other}"),
        }
    }

    fn strings(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    #[test]
    fn reads_every_setting() {
        let workspace = workspace_with(FULL_CONFIG);

        assert_eq!(
            load_office_config(&workspace.path().join(OFFICE_CONFIG_FILE)).unwrap(),
            OfficeConfig {
                multirepo: None,
                office: None,
                repos: IndexMap::new(),
                agents: ".claude/agents".to_owned(),
                coordinator: CoordinatorConfig {
                    agent: "pm-coordinator".to_owned(),
                    department: Some("pm".to_owned()),
                    model: Some("fable".to_owned()),
                    backup_model: Some("opus".to_owned()),
                    effort: Some(EffortLevel::Xhigh),
                    person: Some(".claude/office/coordinator.md".to_owned()),
                    instructions: Some(".claude/office/coordinator-instructions.md".to_owned()),
                },
                assistant: AssistantConfig {
                    person: Some(".claude/office/assistant.md".to_owned()),
                },
                company: CompanyConfig {
                    name: Some("Example".to_owned()),
                    country: Some("AF".to_owned()),
                    market: Some("Central Asia".to_owned()),
                    language: Some("Dari".to_owned()),
                    currency: Some("AFN".to_owned()),
                    time_zone: Some("Asia/Kabul".to_owned()),
                    weekend: Some("Friday".to_owned()),
                },
                rooms: IndexMap::from([
                    ("management".to_owned(), strings(&["pm", "ba"])),
                    ("lab".to_owned(), vec![]),
                ]),
                sign_in: SignInConfig {
                    github_org: Some("example-org".to_owned()),
                },
                writers: IndexMap::from([(
                    "hr-policy".to_owned(),
                    WriterConfig {
                        paths: strings(&[".claude/agents"]),
                        programs: strings(&["git", "gh"]),
                        commands: strings(&["yarn nx run docs:check"]),
                        clean_checkout: true,
                    },
                )]),
                work: WorkConfig {
                    usage: UsageThresholds {
                        no_new_tasks_from: 75,
                        ..UsageThresholds::default()
                    },
                    release_time: "19:30".to_owned(),
                    owner_chat: OwnerChatConfig {
                        wait_for_more_seconds: 20,
                        quiet_hours: QuietHours {
                            from: "23:00".to_owned(),
                            to: "08:00".to_owned(),
                        },
                        ..OwnerChatConfig::default()
                    },
                    projects: IndexMap::from([(
                        "shop".to_owned(),
                        ProjectConfig {
                            directory: Some("../shop".to_owned()),
                            also_called: strings(&["the shop"]),
                            environment: BTreeMap::from([("API_URL".to_owned(), "http://localhost:4001".to_owned())]),
                            tasks: Some(TaskPlatformConfig::Clickup {
                                list: "901".to_owned(),
                                token_variable: "CLICKUP_TOKEN".to_owned(),
                                done_status: "done".to_owned(),
                            }),
                            ..ProjectConfig::default()
                        },
                    )]),
                    ..WorkConfig::default()
                },
            }
        );
    }

    #[test]
    fn keeps_the_rooms_in_the_order_the_file_lists_them() {
        let workspace = workspace_with(FULL_CONFIG);

        let config = load_office_config(&workspace.path().join(OFFICE_CONFIG_FILE)).unwrap();

        assert_eq!(config.rooms.keys().collect::<Vec<_>>(), ["management", "lab"]);
    }

    #[test]
    fn fills_in_what_a_minimal_config_leaves_out() {
        let workspace = workspace_with("coordinator:\n  agent: pm-coordinator\n");

        let config = load_office_config(&workspace.path().join(OFFICE_CONFIG_FILE)).unwrap();

        assert_eq!(config.agents, ".claude/agents");
        assert_eq!(config.assistant, AssistantConfig::default());
        assert!(config.rooms.is_empty());
        assert_eq!(config.sign_in.github_org, None);
        assert!(config.writers.is_empty());
    }

    #[test]
    fn gives_a_writer_no_programs_or_commands_and_no_wait_unless_it_names_them() {
        let workspace =
            workspace_with("coordinator:\n  agent: pm-coordinator\nwriters:\n  hr-policy:\n    paths: [docs]\n");

        let writer = &load_office_config(&workspace.path().join(OFFICE_CONFIG_FILE))
            .unwrap()
            .writers["hr-policy"];

        assert_eq!(
            writer,
            &WriterConfig {
                paths: strings(&["docs"]),
                programs: vec![],
                commands: vec![],
                clean_checkout: false,
            }
        );
    }

    #[test]
    fn refuses_a_workspace_without_the_config_file() {
        let workspace = tempfile::tempdir().unwrap();

        assert!(matches!(
            load_office_config(&workspace.path().join(OFFICE_CONFIG_FILE)).unwrap_err(),
            WorkspaceError::ConfigNotFound(_)
        ));
    }

    #[test]
    fn refuses_a_file_that_is_not_yaml() {
        assert_eq!(problem_of("agents: [docs\n"), "it is not valid YAML");
    }

    #[test]
    fn names_the_first_wrong_field() {
        let cases = [
            ("agents: .claude/agents\n", "coordinator: is required"),
            (
                "agents: ../elsewhere\ncoordinator:\n  agent: pm-coordinator\n",
                "agents: must be a path inside the workspace",
            ),
            (
                "agents: /etc\ncoordinator:\n  agent: pm-coordinator\n",
                "agents: must be a path inside the workspace",
            ),
            (
                "coordinator:\n  agent: pm-coordinator\nwriters:\n  hr-policy:\n    programs: [git]\n",
                "writers.hr-policy.paths: is required",
            ),
            (
                "coordinator:\n  agent: pm-coordinator\nwriters:\n  hr-policy:\n    paths: [docs]\n    programs: [git push]\n",
                "writers.hr-policy.programs.0: must be a program's name",
            ),
            (
                "coordinator:\n  agent: pm-coordinator\nroom: {}\n",
                "room: is not a setting the office reads",
            ),
            (
                "coordinator:\n  agent: pm-coordinator\ncompany:\n  country: Afghanistan\n",
                "company.country: must be a country's two-letter code",
            ),
            (
                "coordinator:\n  agent: pm-coordinator\nwork:\n  usage:\n    pause-from: 70\n",
                "work.usage: few-agents-from, no-new-tasks-from and pause-from must rise",
            ),
            (
                "coordinator:\n  agent: pm-coordinator\nwork:\n  release-time: late\n",
                "work.release-time: must be a time",
            ),
            (
                "coordinator:\n  agent: pm-coordinator\nwork:\n  owner-chat:\n    quiet-hours: {from: midnight}\n",
                "work.owner-chat.quiet-hours.from: must be a time",
            ),
            (
                "coordinator:\n  agent: pm-coordinator\nwork:\n  agents:\n    builder: dev\n    reviewer: dev\n",
                "work.agents.builder: must be another agent",
            ),
            (
                "coordinator:\n  agent: pm-coordinator\nwork:\n  projects:\n    shop:\n      base-branch: main\n      integration-branch: main\n",
                "work.projects.shop.integration-branch: must be another branch",
            ),
            (
                "coordinator:\n  agent: pm-coordinator\nwork:\n  projects:\n    shop:\n      code-pages: ../pages\n",
                "work.projects.shop.code-pages: must be a path inside the workspace",
            ),
            (
                "coordinator:\n  agent: pm-coordinator\nwork:\n  projects:\n    shop:\n      production: {url: \"shop.example.org:443\"}\n",
                "work.projects.shop.production.url: must be a full address",
            ),
            (
                "coordinator:\n  agent: pm-coordinator\nwork:\n  projects:\n    shop:\n      environment: {API-URL: x}\n",
                "work.projects.shop.environment: “API-URL” isn't a variable's name",
            ),
            (
                "departments: docs\ncoordinator:\n  agent: pm-coordinator\n",
                "departments: is not a setting the office reads",
            ),
        ];

        for (text, expected) in cases {
            let problem = problem_of(text);
            assert!(
                problem.starts_with(expected),
                "{problem:?} should start with {expected:?}"
            );
        }
    }
}
