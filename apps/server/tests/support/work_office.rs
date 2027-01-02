use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::{Duration, Instant};

use agent_office::app::build_office_state::build_office_state;
use agent_office::app::office_state::OfficeState;
use agent_office::app::office_state_sources::OfficeStateSources;
use agent_office::database::open_office_database::open_office_database;
use agent_office::events::office_event::OfficeEvent;
use agent_office::github::github_service::GithubService;
use agent_office::multirepo::build_home_config::build_home_config;
use agent_office::settings::environment::Environment;
use agent_office::settings::resolve_office_settings::resolve_office_settings;
use agent_office::settings::saved_settings::SavedSettings;
use agent_office::work::clock::Clock;
use agent_office::work::handoffs::handoff::Handoff;
use agent_office::work::handoffs::handoff_writer::HandoffWriter;
use agent_office::work::messages::answer_plain_messages::answer_plain_messages;
use agent_office::work::messages::answer_slow_messages::answer_slow_messages;
use agent_office::work::messages::ask_coordinator::ask_coordinator;
use agent_office::work::owner::owner_place::OwnerPlace;
use agent_office::work::preparation::constants::PROJECT_PREPARATIONS;
use agent_office::work::preparation::project_preparation::ProjectPreparation;
use agent_office::work::preparation::project_preparations::ProjectPreparations;
use agent_office::work::talk::speaker::Speaker;
use agent_office::work::tasks::feature::Feature;
use agent_office::work::tasks::feature_state::FeatureState;
use agent_office::work::tasks::work_task::WorkTask;
use agent_office::workspace::load_office_config::load_office_config;
use agent_office::workspace::office_layout::OfficeLayout;
use agent_office::workspace::read_home_layout::read_home_layout;
use serde_json::Value;
use tempfile::TempDir;

use super::constants::{OFFICE_CONFIG_FILE, TEST_WORKSPACE};
use super::copy_test_workspace::copy_directory;
use super::fake_pull_requests::FakePullRequests;
use super::mark_prepared::mark_prepared;
use super::scripted_claude::{Script, ScriptedClaude};

/// 2026-12-28, a Monday, at noon in the test company's time zone.
pub const NOON: i64 = 1_798_444_800;

const PATIENCE: Duration = Duration::from_secs(60);

pub const SHOP: &str = "
work:
  projects:
    shop:
      app:
        start: open index.html
        url: http://localhost:4000
      release-without-alpha: true
";

/// Two projects with a repository each, as in an office home.
pub const SHOP_AND_BLOG: &str = "
work:
  projects:
    shop:
      app:
        start: open index.html
        url: http://localhost:4000
      release-without-alpha: true
    blog:
      directory: ../blog
      app:
        start: open index.html
        url: http://localhost:4001
      release-without-alpha: true
";

/// What an office home's `office.yml` says before its repositories or its work.
const HOME: &str = "office: {name: Example Office}
coordinator: {agent: coordinator}
company: {time-zone: Asia/Baku}
";

const COORDINATOR_PERSON: &str = r##"person:
  name: Aysel
  gender: female
  look: {"skin": "#c98e64", "hair": "bun", "hairColor": "#1c1410", "top": "#0f766e", "bottom": "#1e293b", "glasses": false, "beard": false}
"##;

const REPOSITORY_OFFICE: &str = "coordinator: {agent: coordinator}
work:
  model: sonnet
  projects:
    {name}:
      app:
        start: open index.html
        url: http://localhost:4000
      release-without-alpha: true
";

/// The office working by itself on a project with a real git repository and remote, with a script for
/// its agents, a stand-in for GitHub's pull requests and a clock that only the test moves.
pub struct WorkOffice {
    pub claude: ScriptedClaude,
    pub github: FakePullRequests,
    pub state: OfficeState,
    layout: OfficeLayout,
    folder: Arc<TempDir>,
    time: Arc<AtomicI64>,
}

impl WorkOffice {
    pub fn start(script: Script) -> Self {
        Self::start_with(SHOP, script)
    }

    pub fn start_with(work: &str, script: Script) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path();
        git(root, &["init", "--quiet", "--bare", "-b", "main", "remote.git"]);
        git(root, &["clone", "--quiet", "remote.git", "workspace"]);
        let workspace = root.join("workspace");
        copy_directory(Path::new(TEST_WORKSPACE), &workspace);
        let config_file = workspace.join(OFFICE_CONFIG_FILE);
        let config = std::fs::read_to_string(&config_file).unwrap();
        std::fs::write(&config_file, format!("{config}{work}")).unwrap();
        std::fs::create_dir_all(workspace.join("e2e")).unwrap();
        std::fs::write(workspace.join("e2e/first.spec.ts"), "test('it opens');\n").unwrap();
        git(&workspace, &["add", "--all"]);
        git(&workspace, &["commit", "--quiet", "-m", "first"]);
        git(&workspace, &["push", "--quiet", "origin", "HEAD:main"]);
        if work.contains("../blog") {
            create_repository(root, "blog");
        }
        let claude = ScriptedClaude::new(script);
        let github = FakePullRequests::default();
        let time = Arc::new(AtomicI64::new(NOON));
        let layout = OfficeLayout::of_workspace(&workspace);

        Self {
            state: open(&layout, root, &claude, &github, &time),
            layout,
            claude,
            github,
            folder: Arc::new(folder),
            time,
        }
    }

    /// An office home with a shop and a blog in `repos/`.
    pub fn start_home(script: Script) -> Self {
        Self::start_home_of(&["shop", "blog"], script)
    }

    /// An office home that was made from a shop, which stays the repository its agents work in.
    pub fn start_home_made_from_a_shop(script: Script) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path().canonicalize().unwrap();
        let home = root.join("home");
        std::fs::create_dir_all(home.join("repos")).unwrap();
        create_repository(&root, "shop");
        std::fs::rename(root.join("shop"), home.join("repos/shop")).unwrap();
        let config = build_home_config("shop", &format!("{HOME}{SHOP}"));
        std::fs::write(home.join("office.yml"), config).unwrap();
        let claude = ScriptedClaude::new(script);
        let github = FakePullRequests::default();
        let time = Arc::new(AtomicI64::new(NOON));
        let layout = read_home_layout(&home).unwrap();

        Self {
            state: open(&layout, &root, &claude, &github, &time),
            layout,
            claude,
            github,
            folder: Arc::new(folder),
            time,
        }
    }

    /// An office home with these of the two repositories. Each has an office of its own, and the blog's
    /// has a coordinator and roles of its own.
    pub fn start_home_of(names: &[&str], script: Script) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path().canonicalize().unwrap();
        let repositories = root.join("home/repos");
        std::fs::create_dir_all(&repositories).unwrap();
        let repos: String = names
            .iter()
            .map(|name| format!("  {name}: {{github: example-org/{name}}}\n"))
            .collect();
        std::fs::write(root.join("home/office.yml"), format!("{HOME}repos:\n{repos}")).unwrap();
        for name in names {
            create_repository(&root, name);
            let repository = repositories.join(name);
            std::fs::rename(root.join(name), &repository).unwrap();
            let file = repository.join(OFFICE_CONFIG_FILE);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, REPOSITORY_OFFICE.replace("{name}", name)).unwrap();
        }
        if names.contains(&"blog") {
            describe_blog_agents(&repositories.join("blog/.claude/agents"));
        }
        let claude = ScriptedClaude::new(script);
        let github = FakePullRequests::default();
        let time = Arc::new(AtomicI64::new(NOON));
        let layout = OfficeLayout::of_home(&root.join("home"), None);

        Self {
            state: open(&layout, &root, &claude, &github, &time),
            layout,
            claude,
            github,
            folder: Arc::new(folder),
            time,
        }
    }

    /// Kills the office where it is and starts it again over the same files, with its first look at
    /// what the last one left behind.
    pub async fn restart(&mut self) {
        for (_, step) in self.state.work.running.lock().unwrap().drain() {
            step.handle.abort();
        }
        self.state = open(&self.layout, self.folder.path(), &self.claude, &self.github, &self.time);
        self.state.work.recover().await;
    }

    /// Has the office know its projects without having prepared them, as one does that was updated.
    pub fn forget_preparations(&self) {
        let store = &self.state.work.tools.store;
        let mut preparations: ProjectPreparations = store.value(PROJECT_PREPARATIONS).unwrap().unwrap_or_default();
        for preparation in preparations.values_mut() {
            *preparation = ProjectPreparation::default();
        }
        store.set_value(PROJECT_PREPARATIONS, &preparations).unwrap();
    }

    /// The folder that holds the repositories, their remotes and the office's own files.
    pub fn root(&self) -> &Path {
        self.folder.path()
    }

    pub fn workspace(&self) -> PathBuf {
        self.folder.path().join("workspace")
    }

    /// The office home's own folder, as the office names it.
    pub fn home(&self) -> PathBuf {
        self.folder.path().canonicalize().unwrap().join("home")
    }

    /// What git answers in the remote.
    pub fn remote(&self, arguments: &[&str]) -> String {
        git(&self.folder.path().join("remote.git"), arguments)
    }

    pub fn pass_time(&self, seconds: i64) {
        self.time.fetch_add(seconds, Ordering::Relaxed);
    }

    pub fn ask_for(&self, request: &str) -> i64 {
        self.ask_in("shop", request)
    }

    pub fn ask_in(&self, project: &str, request: &str) -> i64 {
        self.state
            .work
            .tools
            .store
            .add_feature(Feature::new(project, request))
            .unwrap()
            .id
    }

    pub fn tasks(&self) -> Vec<WorkTask> {
        self.state.work.tools.store.tasks().unwrap()
    }

    pub fn task(&self, title: &str) -> WorkTask {
        self.tasks().into_iter().find(|task| task.title == title).unwrap()
    }

    pub fn feature(&self, id: i64) -> Feature {
        self.state.work.tools.store.feature(id).unwrap().unwrap()
    }

    /// Everything one role left on a task, oldest first.
    pub fn handoffs(&self, task: &WorkTask, role: Speaker) -> Vec<Handoff> {
        let writer = HandoffWriter { task_id: task.id, role };

        self.state.work.tools.handoffs.handoffs_after(writer, 0).unwrap()
    }

    /// Whether a task was put off until its question is answered.
    pub fn task_waits(&self, title: &str) -> bool {
        self.tasks()
            .iter()
            .any(|task| task.title == title && task.waits_for_question.is_some())
    }

    /// A feature's thread, as who said it and what.
    pub fn thread(&self, id: i64) -> Vec<(&'static str, String)> {
        let messages = self.state.work.tools.talk.store.messages(id).unwrap();

        messages
            .into_iter()
            .map(|message| (message.speaker.name(), message.text))
            .collect()
    }

    /// Whether every test of the feature passed, released or not.
    pub fn has_passed(&self, id: i64) -> bool {
        matches!(self.feature(id).state, FeatureState::Passed | FeatureState::Released)
    }

    /// Commits a file to the branch only the owner merges to, as the owner.
    pub fn owner_commits(&self, path: &str, content: &str) {
        let workspace = self.workspace();
        let file = workspace.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, content).unwrap();
        git(&workspace, &["pull", "--quiet", "--ff-only", "origin", "main"]);
        git(&workspace, &["add", "--all"]);
        git(&workspace, &["commit", "--quiet", "-m", "The owner's own"]);
        git(&workspace, &["push", "--quiet", "origin", "HEAD:main"]);
    }

    /// Has the owner say something, and answers what the office says back.
    pub async fn say(&self, text: &str) -> String {
        self.told();
        let work = &self.state.work;
        work.receive(&uuid::Uuid::new_v4().to_string(), &OwnerPlace::General, text, &[])
            .unwrap();
        answer_plain_messages(work).await.unwrap();
        answer_slow_messages(work).await.unwrap();
        self.state.pm.start();
        ask_coordinator(work, &self.state.pm).await.unwrap();

        self.told().join("\n---\n")
    }

    /// Everything the office's main chat shows, as who said it and what.
    pub fn chat(&self) -> Vec<(String, String)> {
        let events = self.state.events.subscribe().replay;

        events
            .into_iter()
            .filter_map(|event| match event {
                OfficeEvent::ChatMessage(message) if message.conversation_id.is_none() => {
                    Some((message.actor_id, message.text))
                }
                _ => None,
            })
            .collect()
    }

    /// Everything the page was told so far, as it reads it.
    pub fn events(&self) -> Vec<Value> {
        let events = self.state.events.subscribe().replay;

        events
            .iter()
            .filter_map(|event| serde_json::to_value(event).ok())
            .collect()
    }

    /// The pictures the office's main chat shows, in order.
    pub fn chat_images(&self) -> Vec<String> {
        let events = self.state.events.subscribe().replay;

        events
            .into_iter()
            .filter_map(|event| match event {
                OfficeEvent::ChatMessage(message) => message.image_ids,
                _ => None,
            })
            .flatten()
            .collect()
    }

    /// Looks for work once, and lets what it started end.
    pub async fn tick(&self) {
        self.state.work.tick().await.unwrap();
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    /// Lets the office work until `is_done`, moving the clock on a little each time nothing runs, as
    /// after a failure.
    pub async fn work_until(&self, is_done: impl Fn(&Self) -> bool) {
        let started = Instant::now();
        while !is_done(self) {
            assert!(started.elapsed() < PATIENCE, "still waiting: {:#?}", self.tasks());
            self.tick().await;
            if self.state.work.running_count() == 0 {
                self.pass_time(10);
            }
        }
    }

    /// Everything the owner is to be told and wasn't sent yet, taken off the list.
    pub fn told(&self) -> Vec<String> {
        let store = &self.state.work.tools.store;
        let notes = store.notes().unwrap();
        store
            .remove_notes(&notes.iter().map(|note| note.id).collect::<Vec<_>>())
            .unwrap();

        notes.into_iter().map(|note| note.text).collect()
    }
}

fn open(
    layout: &OfficeLayout,
    root: &Path,
    claude: &ScriptedClaude,
    github: &FakePullRequests,
    time: &Arc<AtomicI64>,
) -> OfficeState {
    let environment = Environment::from([
        (
            "CLAUDE_CONFIG_DIR".to_owned(),
            root.join("claude").to_string_lossy().into_owned(),
        ),
        ("AGENT_OFFICE_GITHUB_CLIENT_ID".to_owned(), "Iv1.test-app".to_owned()),
        (
            "AGENT_OFFICE_GITHUB_CLIENT_SECRET".to_owned(),
            "test-app-secret".to_owned(),
        ),
    ]);
    let time = time.clone();

    let state = build_office_state(OfficeStateSources {
        config: load_office_config(&layout.config_file).unwrap(),
        settings: resolve_office_settings(&SavedSettings::new(), &environment).unwrap(),
        layout: layout.clone(),
        database: open_office_database(&root.join("office.db")).unwrap(),
        github: GithubService::new("github.com").unwrap(),
        environment,
        time_zone: Some("Asia/Baku".to_owned()),
        claude: claude.starter(),
        programs: github.runner(),
        work_directory: root.join("work"),
        clock: Clock::new(move || time.load(Ordering::Relaxed)),
    })
    .unwrap();
    mark_prepared(&state);

    state
}

/// The blog's coordinator and its two roles.
fn describe_blog_agents(agents: &Path) {
    std::fs::create_dir_all(agents).unwrap();
    for (id, text) in [
        ("coordinator", "The blog comes first."),
        ("web", "You build pages."),
        ("server", "You build services."),
    ] {
        let person = if id == "coordinator" { COORDINATOR_PERSON } else { "" };
        let agent = format!("---\nname: {id}\ndescription: Does {id} work.\nmodel: haiku\n{person}---\n\n{text}\n");
        std::fs::write(agents.join(format!("{id}.md")), agent).unwrap();
    }
}

/// A small repository with a remote of its own.
pub fn create_repository(root: &Path, name: &str) {
    let remote = format!("{name}.git");
    git(root, &["init", "--quiet", "--bare", "-b", "main", &remote]);
    git(root, &["clone", "--quiet", &remote, name]);
    let checkout = root.join(name);
    std::fs::create_dir_all(checkout.join("e2e")).unwrap();
    std::fs::write(checkout.join("e2e/first.spec.ts"), "test('it opens');\n").unwrap();
    git(&checkout, &["add", "--all"]);
    git(&checkout, &["commit", "--quiet", "-m", "first"]);
    git(&checkout, &["push", "--quiet", "origin", "HEAD:main"]);
}

/// Whether git did it.
pub fn try_git(directory: &Path, arguments: &[&str]) -> bool {
    run_git(directory, arguments).status.success()
}

pub fn git(directory: &Path, arguments: &[&str]) -> String {
    let output = run_git(directory, arguments);
    assert!(
        output.status.success(),
        "git {arguments:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

fn run_git(directory: &Path, arguments: &[&str]) -> Output {
    let identity = [
        "-c",
        "commit.gpgsign=false",
        "-c",
        "user.name=Owner",
        "-c",
        "user.email=owner@example.com",
    ];

    Command::new("git")
        .args(identity)
        .args(arguments)
        .current_dir(directory)
        .output()
        .unwrap()
}
