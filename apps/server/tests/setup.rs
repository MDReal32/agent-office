mod support;

use std::net::TcpListener;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use agent_office::database::constants::DATABASE_FILE_NAME;
use agent_office::launch::read_workspace_settings::read_workspace_settings;
use agent_office::multirepo::build_new_home_config::build_new_home_config;
use agent_office::settings::environment::Environment;
use agent_office::settings::saved_settings::SavedSettings;
use agent_office::settings::setting_key::SettingKey;
use agent_office::setup::office_source::OfficeSource;
use agent_office::setup::run_setup::run_setup;
use agent_office::setup::setup_context::SetupContext;
use agent_office::setup::setup_error::SetupError;
use agent_office::workspace::constants::OFFICE_CONFIG_FILE;
use agent_office::workspace::load_office_config::load_office_config;
use agent_office::workspace::office_info::OfficeInfo;
use serde_json::{Value, json};
use support::copy_test_workspace::copy_test_workspace;
use support::fake_discord::{BOT_TOKEN, FakeDiscord};
use support::fake_server::SERVER;
use support::scripted_prompter::ScriptedPrompter;
use support::serve_github_check::serve_github_check;
use support::sign_owner_in::sign_owner_in;
use tempfile::TempDir;

/// Names and texts of the files a workspace starts with.
type WorkspaceFiles = &'static [(&'static str, &'static str)];

const FIRST_ANSWERS: [&str; 10] = [
    "http://localhost:4100",
    "",
    "",
    "Iv1.wrong",
    "wrong",
    "Iv1.right",
    "right-secret",
    "setup-token",
    "tok",
    "",
];

const FRESH_ANSWERS: [&str; 8] = ["", "", "", "new-org", "Iv1.right", "right-secret", "", ""];

const KEEP_ANSWERS: [&str; 8] = [""; 8];

fn checkout() -> OfficeSource {
    OfficeSource::Checkout(PathBuf::from("/opt/agent-office"))
}

fn git_init(directory: &Path) {
    let status = Command::new("git")
        .args(["init", "--quiet"])
        .current_dir(directory)
        .status()
        .unwrap();
    assert!(status.success());
}

fn create_workspace() -> TempDir {
    let workspace = copy_test_workspace();
    git_init(workspace.path());

    workspace
}

async fn set_up_with(
    discord_api: &str,
    directory: &Path,
    office_source: OfficeSource,
    answers: &[&str],
    environment: &[(&str, &str)],
) -> (ScriptedPrompter, Result<String, SetupError>) {
    let endpoints = serve_github_check().await;
    let context = SetupContext {
        start_directory: directory.canonicalize().unwrap(),
        office_source,
        environment: environment
            .iter()
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect::<Environment>(),
        time_zone: Some("Asia/Baku".to_owned()),
        find_github: Box::new(move |_| endpoints.clone()),
        discord_api: discord_api.to_owned(),
        open_page: Box::new(|link| {
            tokio::spawn(sign_owner_in(link.to_owned()));
        }),
    };
    let mut prompter = ScriptedPrompter::new(answers);
    let ended = run_setup(&mut prompter, &context).await;

    (prompter, ended)
}

async fn set_up_from(
    directory: &Path,
    office_source: OfficeSource,
    answers: &[&str],
    environment: &[(&str, &str)],
) -> (ScriptedPrompter, Result<String, SetupError>) {
    set_up_with("http://127.0.0.1:9", directory, office_source, answers, environment).await
}

async fn set_up(directory: &Path, answers: &[&str]) -> (ScriptedPrompter, Result<String, SetupError>) {
    set_up_from(directory, checkout(), answers, &[]).await
}

/// Where no program listens, for an office that setup signs its owner in at.
fn free_address() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();

    format!("http://localhost:{}", listener.local_addr().unwrap().port())
}

fn read(directory: &Path, file: &str) -> String {
    std::fs::read_to_string(directory.join(file)).unwrap()
}

fn read_json(directory: &Path, file: &str) -> Value {
    serde_json::from_str(&read(directory, file)).unwrap()
}

/// Every file under `directory` besides git's own, with what is in it.
fn read_tree(directory: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        if path.ends_with(".git") {
            continue;
        }
        if path.is_dir() {
            files.extend(read_tree(&path));
        } else {
            files.push((path.clone(), std::fs::read(&path).unwrap()));
        }
    }
    files.sort();

    files
}

/// A folder with package managers that write down how they were called, and add the office to the
/// workspace's `package.json` as the real ones do.
fn create_package_managers() -> TempDir {
    let folder = tempfile::tempdir().unwrap();
    for name in ["npm", "yarn", "pnpm", "bun"] {
        let file = folder.path().join(name);
        let script = format!(
            "#!/bin/sh\necho \"{name} $*\" >> \"$CALLS\"\n[ -n \"$BROKEN\" ] && exit 3\nprintf '{{\"name\":\"app\",\"devDependencies\":{{\"@agent-office/cli\":\"1.0.0\"}}}}' > package.json\n"
        );
        std::fs::write(&file, script).unwrap();
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    folder
}

async fn set_up_package(
    directory: &Path,
    answers: &[&str],
    environment: &[(&str, &str)],
) -> (ScriptedPrompter, Result<String, SetupError>, Vec<String>) {
    let managers = create_package_managers();
    let path = format!("{}:/usr/bin:/bin", managers.path().display());
    let calls = managers.path().join("calls");
    let mut full = vec![("PATH", path.as_str()), ("CALLS", calls.to_str().unwrap())];
    full.extend_from_slice(environment);
    let (prompter, ended) = set_up_from(directory, OfficeSource::Package, answers, &full).await;
    let calls = std::fs::read_to_string(&calls).unwrap_or_default();

    (prompter, ended, calls.lines().map(str::to_owned).collect())
}

#[tokio::test]
async fn asks_again_for_a_github_app_github_refuses_then_saves_every_answer() {
    let workspace = create_workspace();

    let (prompter, ended) = set_up(workspace.path(), &FIRST_ANSWERS).await;

    assert_eq!(
        ended.unwrap(),
        "Start the office with `agent-office start` in the workspace."
    );
    assert_eq!(prompter.answers_left(), 0);
    assert!(prompter.has_said("GitHub refused this client ID and secret. Check them and try again."));
    assert!(prompter.has_said("http://localhost:4100/ooauth2/callback/github"));
    let expected = [
        (SettingKey::OfficeUrl, "http://localhost:4100"),
        (SettingKey::GithubHost, "github.com"),
        (SettingKey::GithubClientId, "Iv1.right"),
        (SettingKey::GithubClientSecret, "right-secret"),
        (SettingKey::ClaudeCredential, "token"),
        (SettingKey::ClaudeToken, "tok"),
    ];
    assert_eq!(
        read_workspace_settings(&workspace.path().join(DATABASE_FILE_NAME)).unwrap(),
        SavedSettings::from(expected.map(|(key, value)| (key, value.to_owned())))
    );
    let mode = std::fs::metadata(workspace.path().join("agent-office.db"))
        .unwrap()
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o600);
}

#[tokio::test]
async fn ignores_the_database_in_git_and_writes_hr_among_the_workspace_agents() {
    let workspace = create_workspace();

    set_up(workspace.path(), &FIRST_ANSWERS).await.1.unwrap();

    assert!(read(workspace.path(), ".gitignore").contains("agent-office.db\n"));
    assert!(workspace.path().join(".claude/agents/hr.md").exists());
    let status = Command::new("git")
        .args(["status", "--porcelain", "--untracked-files=all"])
        .current_dir(workspace.path())
        .output()
        .unwrap();
    assert!(!String::from_utf8(status.stdout).unwrap().contains("agent-office.db"));
}

#[tokio::test]
async fn changes_nothing_when_run_again_with_enter_only_and_names_an_overriding_variable() {
    let workspace = create_workspace();
    set_up(workspace.path(), &FIRST_ANSWERS).await.1.unwrap();
    let saved = read_workspace_settings(&workspace.path().join(DATABASE_FILE_NAME)).unwrap();
    let is_database = |file: &(PathBuf, Vec<u8>)| file.0.to_string_lossy().contains("agent-office.db");
    let files = |directory: &Path| {
        read_tree(directory)
            .into_iter()
            .filter(|file| !is_database(file))
            .collect::<Vec<_>>()
    };
    let before = files(workspace.path());

    let overriding = [("AGENT_OFFICE_URL", "http://localhost:4200")];
    let (prompter, ended) = set_up_from(workspace.path(), checkout(), &KEEP_ANSWERS, &overriding).await;

    ended.unwrap();
    assert_eq!(
        read_workspace_settings(&workspace.path().join(DATABASE_FILE_NAME)).unwrap(),
        saved
    );
    assert_eq!(files(workspace.path()), before);
    assert!(prompter.has_said("Kept the workspace's own hr.md"));
    assert!(prompter.has_said("AGENT_OFFICE_URL is set in the environment and overrides the saved setting."));
}

#[tokio::test]
async fn forgets_the_claude_token_once_the_owner_picks_the_machine_login() {
    let workspace = create_workspace();
    set_up(workspace.path(), &FIRST_ANSWERS).await.1.unwrap();

    let answers = ["", "", "", "", "", "This machine's", ""];
    set_up(workspace.path(), &answers).await.1.unwrap();

    let saved = read_workspace_settings(&workspace.path().join(DATABASE_FILE_NAME)).unwrap();
    assert_eq!(saved[&SettingKey::ClaudeCredential], "login");
    assert_eq!(saved.get(&SettingKey::ClaudeToken), None);
}

#[tokio::test]
async fn creates_an_office_at_the_root_of_the_git_checkout_it_runs_in() {
    let repository = tempfile::tempdir().unwrap();
    let root = repository.path().canonicalize().unwrap();
    git_init(&root);
    let subfolder = root.join("packages/app");
    std::fs::create_dir_all(&subfolder).unwrap();

    let (prompter, ended) = set_up(&subfolder, &FRESH_ANSWERS).await;

    ended.unwrap();
    assert_eq!(prompter.answers_left(), 0);
    assert!(prompter.has_said(&format!(
        "No office here yet. Setup would make {} its workspace.",
        root.display()
    )));
    let config = load_office_config(&root.join(OFFICE_CONFIG_FILE)).unwrap();
    assert_eq!(config.sign_in.github_org.as_deref(), Some("new-org"));
    assert!(root.join("agent-office.db").exists());
    assert!(root.join(".claude/agents/hr.md").exists());
    assert_eq!(
        read_json(&root, ".claude/settings.json"),
        json!({
            "extraKnownMarketplaces": {
                "agent-office": { "source": { "source": "directory", "path": "/opt/agent-office" } }
            },
            "enabledPlugins": { "agent-office@agent-office": true }
        })
    );
}

#[tokio::test]
async fn creates_it_at_the_root_of_a_node_monorepo_outside_git() {
    let monorepo = tempfile::tempdir().unwrap();
    std::fs::write(
        monorepo.path().join("package.json"),
        r#"{"workspaces": ["packages/*"]}"#,
    )
    .unwrap();
    let subfolder = monorepo.path().join("packages/app");
    std::fs::create_dir_all(&subfolder).unwrap();

    set_up(&subfolder, &FRESH_ANSWERS).await.1.unwrap();

    assert!(monorepo.path().join(".claude/office/office.yml").exists());
    assert!(!subfolder.join(".claude").exists());
}

#[tokio::test]
async fn creates_it_in_the_folder_it_runs_in_outside_git_and_monorepos() {
    let folder = tempfile::tempdir().unwrap();

    set_up(folder.path(), &FRESH_ANSWERS).await.1.unwrap();

    assert!(folder.path().join(".claude/office/office.yml").exists());
}

#[tokio::test]
async fn writes_nothing_until_every_question_is_answered() {
    let workspace = create_workspace();
    let folder = tempfile::tempdir().unwrap();
    let before = read_tree(workspace.path());

    for answered in 0..FIRST_ANSWERS.len() {
        let ended = set_up(workspace.path(), &FIRST_ANSWERS[..answered]).await.1;
        assert!(matches!(ended, Err(SetupError::Stopped)), "{answered}: {ended:?}");
    }
    for answered in 0..FRESH_ANSWERS.len() {
        let ended = set_up(folder.path(), &FRESH_ANSWERS[..answered]).await.1;
        assert!(matches!(ended, Err(SetupError::Stopped)), "{answered}: {ended:?}");
    }
    let refused = set_up(folder.path(), &["No"]).await.1;
    assert_eq!(refused.unwrap_err().to_string(), "Setup stopped. Nothing was saved.");

    assert_eq!(read_tree(workspace.path()), before);
    assert_eq!(read_tree(folder.path()), []);
}

#[tokio::test]
async fn ends_without_saving_when_github_does_not_say_whether_it_knows_the_app() {
    let folder = tempfile::tempdir().unwrap();

    let (_, ended) = set_up(folder.path(), &["", "", "", "new-org", "Iv1.down", "secret"]).await;

    let error = ended.unwrap_err().to_string();
    assert!(
        error.starts_with("Couldn't check the GitHub App with github.com"),
        "{error}"
    );
    assert_eq!(read_tree(folder.path()), []);
}

#[tokio::test]
async fn asks_again_for_an_answer_it_cannot_use() {
    let folder = tempfile::tempdir().unwrap();
    let answers = [
        "",
        "not an address",
        "https://office.example.com",
        "",
        "https://github.com/x",
        "",
        "github.com/org",
        "new-org",
        "Iv1.right",
        "",
        "right-secret",
        "",
        "",
    ];

    let (prompter, ended) = set_up(folder.path(), &answers).await;

    ended.unwrap();
    for problem in [
        "Give a full address, such as http://localhost:3500.",
        "The office runs agents on this machine",
        "Give the host alone",
        "Use the organization's login",
        "The client secret is needed.",
    ] {
        assert!(prompter.has_said(problem), "{problem}: {:#?}", prompter.said);
    }
}

#[tokio::test]
async fn installs_the_office_with_the_workspace_package_manager_and_adds_its_scripts() {
    let version = env!("CARGO_PKG_VERSION");
    let cases: [(WorkspaceFiles, String, &str); 6] = [
        (
            &[],
            format!("npm install --save-dev @agent-office/cli@{version}"),
            "npm run agent-office",
        ),
        (
            &[("yarn.lock", "")],
            format!("yarn add --dev @agent-office/cli@{version}"),
            "yarn agent-office",
        ),
        (
            &[
                ("yarn.lock", "# yarn lockfile v1\n"),
                ("package.json", r#"{"workspaces": ["a"]}"#),
            ],
            format!("yarn add --dev --ignore-workspace-root-check @agent-office/cli@{version}"),
            "yarn agent-office",
        ),
        (
            &[("pnpm-lock.yaml", "")],
            format!("pnpm add --save-dev @agent-office/cli@{version}"),
            "pnpm agent-office",
        ),
        (
            &[("pnpm-lock.yaml", ""), ("pnpm-workspace.yaml", "packages: []\n")],
            format!("pnpm add --save-dev --workspace-root @agent-office/cli@{version}"),
            "pnpm agent-office",
        ),
        (
            &[("bun.lock", "")],
            format!("bun add --dev @agent-office/cli@{version}"),
            "bun run agent-office",
        ),
    ];

    for (files, command, start) in cases {
        let folder = tempfile::tempdir().unwrap();
        git_init(folder.path());
        for (name, text) in files {
            std::fs::write(folder.path().join(name), text).unwrap();
        }

        let (_, ended, calls) = set_up_package(folder.path(), &FRESH_ANSWERS, &[]).await;

        assert_eq!(
            ended.unwrap(),
            format!("Start the office with `{start}` in the workspace.")
        );
        assert_eq!(calls, [command]);
        assert_eq!(
            read_json(folder.path(), "package.json")["scripts"],
            json!({
                "agent-office": "agent-office start",
                "agent-office:stop": "agent-office stop",
                "agent-office:setup": "agent-office setup"
            })
        );
        assert!(read(folder.path(), ".gitignore").contains("node_modules/\n"));
        assert_eq!(
            read_json(folder.path(), ".claude/settings.json")["extraKnownMarketplaces"]["agent-office"]["source"]["plugins"]
                [0]["source"],
            json!({ "source": "npm", "package": "@agent-office/plugin", "version": version })
        );
    }
}

#[tokio::test]
async fn keeps_an_office_the_workspace_already_installs_and_its_own_start_script() {
    let workspace = create_workspace();
    let manifest = r#"{"devDependencies": {"@agent-office/cli": "^1.0.0"}, "scripts": {"agent-office": "custom"}}"#;
    std::fs::write(workspace.path().join("package.json"), manifest).unwrap();

    let (prompter, ended, calls) = set_up_package(workspace.path(), &FIRST_ANSWERS, &[]).await;

    assert_eq!(
        ended.unwrap(),
        "Start the office with `npx agent-office start` in the workspace."
    );
    assert_eq!(calls, [""; 0]);
    assert!(prompter.has_said("Kept the workspace's @agent-office/cli ^1.0.0"));
    assert_eq!(
        read_json(workspace.path(), "package.json")["scripts"]["agent-office"],
        "custom"
    );
}

#[tokio::test]
async fn says_what_to_run_when_the_install_fails() {
    let workspace = create_workspace();
    std::fs::write(workspace.path().join("package.json"), "{}").unwrap();

    let environment = [("BROKEN", "1"), ("AGENT_OFFICE_PACKAGE", "/tmp/office.tgz")];
    let (_, ended, _) = set_up_package(workspace.path(), &FIRST_ANSWERS, &environment).await;

    let error = ended.unwrap_err().to_string();
    assert!(error.contains("`npm install --save-dev /tmp/office.tgz`"), "{error}");
    assert!(
        !read_workspace_settings(&workspace.path().join(DATABASE_FILE_NAME))
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn saves_the_discord_bot_once_discord_accepts_it_and_forgets_it_again() {
    let workspace = create_workspace();
    set_up(workspace.path(), &FIRST_ANSWERS).await.1.unwrap();
    let discord = FakeDiscord::start().await;
    discord.server().lacks_bot = true;
    let answers = |last: &[&'static str]| [&[""; 7][..], last].concat();
    let environment = [("DISCORD_BOT_TOKEN", "the workspace's own"), ("DISCORD_OWNER_ID", "99")];

    let first = answers(&["With a bot", "me", "42", SERVER, "wrong"]);
    let (prompter, ended) = set_up_with(&discord.address, workspace.path(), checkout(), &first, &environment).await;
    assert!(matches!(ended, Err(SetupError::Stopped)));
    assert!(prompter.has_said("Give the id, a long number."));
    assert!(prompter.has_said("Discord doesn't know the bot's token."));

    let second = answers(&["With a bot", "42", SERVER, BOT_TOKEN]);
    let (prompter, _) = set_up_with(&discord.address, workspace.path(), checkout(), &second, &environment).await;
    assert!(prompter.has_said("The bot isn't in that server. Let it in, then try again: https://discord.com/oauth2/authorize?client_id=101&scope=bot&permissions="));
    assert_eq!(
        read_workspace_settings(&workspace.path().join(DATABASE_FILE_NAME))
            .unwrap()
            .get(&SettingKey::DiscordOwnerId),
        None
    );

    discord.server().lacks_bot = false;
    let (_, ended) = set_up_with(&discord.address, workspace.path(), checkout(), &second, &environment).await;
    ended.unwrap();
    let saved = read_workspace_settings(&workspace.path().join(DATABASE_FILE_NAME)).unwrap();
    assert_eq!(
        SettingKey::DISCORD.map(|key| saved[&key].as_str()),
        ["42", SERVER, BOT_TOKEN]
    );

    set_up(workspace.path(), &answers(&["Without"])).await.1.unwrap();
    let saved = read_workspace_settings(&workspace.path().join(DATABASE_FILE_NAME)).unwrap();
    assert!(SettingKey::DISCORD.iter().all(|key| !saved.contains_key(key)));
}

#[tokio::test]
async fn signs_the_owner_of_an_office_home_in_instead_of_asking_for_an_organization() {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path().canonicalize().unwrap();
    std::fs::write(root.join("office.yml"), build_new_home_config("example-home")).unwrap();
    let answers = ["Example", &free_address(), "", "Iv1.right", "right-secret", "", ""];

    let (prompter, ended) = set_up(&root, &answers).await;

    ended.unwrap();
    assert_eq!(prompter.answers_left(), 0);
    assert!(prompter.has_said("You're signed in as octocat."));
    assert!(!prompter.has_said("username"));
    assert!(prompter.has_said("Permission    none"));
    assert!(!prompter.has_said("GitHub organization"));
    let config = load_office_config(&root.join("office.yml")).unwrap();
    assert_eq!(
        config.office,
        Some(OfficeInfo {
            name: Some("Example".to_owned()),
            owner: Some("octocat".to_owned()),
            update: None,
        })
    );
    assert!(read(&root, "office.yml").contains("# The coordinator who talks with the owner"));

    let before = read(&root, "office.yml");
    let (prompter, ended) = set_up(&root, &[""; 8]).await;
    ended.unwrap();
    assert!(!prompter.has_said("You're signed in"));
    assert_eq!(read(&root, "office.yml"), before);
}

#[tokio::test]
async fn saves_nothing_when_nobody_can_sign_in_at_the_offices_address() {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path().canonicalize().unwrap();
    std::fs::write(root.join("office.yml"), build_new_home_config("example-home")).unwrap();
    let before = read_tree(&root);
    let other_program = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", other_program.local_addr().unwrap());

    let (_, ended) = set_up(&root, &["", &address, "", "Iv1.right", "right-secret"]).await;

    let problem = ended.unwrap_err().to_string();
    assert!(problem.contains("can't be used"), "{problem}");
    assert_eq!(read_tree(&root), before);
}

#[tokio::test]
async fn installs_no_package_into_an_office_home() {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path().canonicalize().unwrap();
    std::fs::write(root.join("office.yml"), build_new_home_config("example-home")).unwrap();
    let address = free_address();
    let answers = ["", &address, "", "Iv1.right", "right-secret", "", ""];

    let (_, ended, calls) = set_up_package(&root, &answers, &[]).await;

    assert_eq!(
        ended.unwrap(),
        "Start the office with `agent-office --multirepo` in the workspace."
    );
    assert_eq!(calls, [""; 0]);
    assert!(!root.join("package.json").exists());
}
