mod support;

use std::path::Path;
use std::time::Duration;

use agent_office::brief::brief_answers::BriefAnswers;
use agent_office::brief::brief_edit::BriefEdit;
use agent_office::brief::brief_overview::BriefOverview;
use agent_office::brief::brief_study::BriefStudy;
use agent_office::brief::constants::COMPANY_BRIEF_FILE;
use agent_office::brief::study_scope::StudyScope;
use agent_office::database::office_database::OfficeDatabase;
use agent_office::database::open_office_database::open_office_database;
use axum::http::StatusCode;
use serde_json::{Value, json};
use support::fake_claude::HANG;
use support::fake_github::FakeGithub;
use support::test_office::TestOffice;
use support::work_office::git;

const HOME: &str = "office: {name: Example Office, owner: octocat}
coordinator: {agent: coordinator}
repos:
  shop: {github: example-org/shop}
  blog: {github: octocat/blog}
";

struct Home {
    office: TestOffice,
    folder: tempfile::TempDir,
    database: OfficeDatabase,
    github: FakeGithub,
}

impl Home {
    async fn start() -> Self {
        let folder = tempfile::tempdir().unwrap();
        std::fs::write(folder.path().join("office.yml"), HOME).unwrap();
        for name in ["shop", "blog"] {
            let repository = folder.path().join("repos").join(name);
            std::fs::create_dir_all(repository.join(".claude/office")).unwrap();
            std::fs::write(
                repository.join(".claude/office/office.yml"),
                "coordinator: {agent: coordinator}\n",
            )
            .unwrap();
            git(&repository, &["init", "--quiet"]);
        }
        let github = FakeGithub::start().await;
        let database = open_office_database(&folder.path().join("agent-office.db")).unwrap();
        let office = TestOffice::start_in_home(folder.path(), database.clone(), github.endpoints());

        Self {
            office,
            folder,
            database,
            github,
        }
    }

    /// Another office over the same folder and database, while the plan stands at `percent`.
    fn restart(self, percent: i64) -> Self {
        let office = TestOffice::start_in_home(self.folder.path(), self.database.clone(), self.github.endpoints());
        let home = Self { office, ..self };
        home.use_plan(percent);

        home
    }

    fn overview(&self, repository: &str) -> BriefOverview {
        self.office.state.brief.overview(Some(repository)).unwrap()
    }

    fn studies(&self) -> Vec<BriefStudy> {
        self.overview("shop")
            .repositories
            .into_iter()
            .map(|repository| repository.study)
            .collect()
    }

    fn use_plan(&self, percent: i64) {
        self.office.claude.set_usage(json!({
            "rate_limits_available": true,
            "rate_limits": {
                "five_hour": { "utilization": percent, "resets_at": null },
                "seven_day": { "utilization": 7, "resets_at": null },
            },
        }));
    }

    async fn until(&self, what: &str, is_so: impl Fn(&Self) -> bool) {
        for _ in 0..500 {
            if is_so(self) {
                return;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("never: {what}; {:?}", self.studies());
    }

    fn has_brief(&self, repository: &str) -> bool {
        repository_file(self.folder.path(), repository, COMPANY_BRIEF_FILE).exists()
    }
}

fn repository_file(home: &Path, repository: &str, file: &str) -> std::path::PathBuf {
    home.join("repos").join(repository).join(file)
}

fn answers_about(product: &str) -> [Value; 3] {
    [
        json!({ "topics": [product] }),
        json!({ "findings": [{ "topic": product, "finding": "Known.", "source": "https://example.com" }] }),
        json!({ "text": format!("# What we do\n\n{product}"), "questions": [], "changes": "" }),
    ]
}

fn edit(text: &str) -> BriefEdit {
    BriefEdit {
        text: text.to_owned(),
        replaces: None,
    }
}

#[tokio::test]
async fn studies_only_the_picked_repository_and_saves_its_brief_there_for_git_to_see() {
    let home = Home::start().await;
    home.office.claude.set_next_answers(answers_about("We write a blog."));

    let started = home
        .office
        .state
        .brief
        .start_study(Some("blog"), BriefAnswers::default())
        .unwrap();
    assert_eq!(started.repository, "blog");
    home.until("the blog has a brief", |home| home.has_brief("blog")).await;

    assert!(!home.has_brief("shop"));
    assert!(home.overview("blog").brief.unwrap().text.contains("We write a blog."));
    assert_eq!(home.overview("shop").brief, None);
    let blog = home.folder.path().join("repos/blog");
    for session in home.office.claude.started() {
        assert_eq!(session.cwd, blog, "a study reads no other repository");
    }
    let seen = git(&blog, &["status", "--porcelain", "--untracked-files=all"]);
    assert!(seen.contains("?? .claude/office/company-brief.md"), "{seen}");
}

#[tokio::test]
async fn studies_every_repository_one_after_another_and_goes_on_after_a_failure() {
    let home = Home::start().await;
    home.use_plan(10);
    let nothing_to_look_up = json!({ "topics": [] });
    home.office.claude.set_next_answers(
        [nothing_to_look_up]
            .into_iter()
            .chain(answers_about("We write a blog.")),
    );

    home.office.state.brief.start_studies(None, StudyScope::All).unwrap();
    assert!(!home.studies().contains(&BriefStudy::Idle), "both are asked for");
    home.until("the blog has a brief", |home| home.has_brief("blog")).await;
    home.until("the queue is done", |home| home.studies()[1] == BriefStudy::Idle)
        .await;

    assert!(matches!(home.studies()[0], BriefStudy::Failed { .. }));
    assert!(!home.has_brief("shop"));
}

#[tokio::test]
async fn studies_only_what_has_no_brief_when_asked_for_the_missing_ones() {
    let home = Home::start().await;
    home.use_plan(10);
    home.office.claude.set_next_answers(answers_about("We write a blog."));
    home.office
        .state
        .brief
        .edit(Some("shop"), edit("We sell tea."))
        .unwrap();

    home.office
        .state
        .brief
        .start_studies(None, StudyScope::Missing)
        .unwrap();
    assert_eq!(home.studies()[0], BriefStudy::Idle);
    home.until("the blog has a brief", |home| home.has_brief("blog")).await;

    assert_eq!(home.overview("shop").brief.unwrap().text, "We sell tea.");
}

#[tokio::test]
async fn starts_no_study_of_many_while_the_plan_is_nearly_used_up() {
    let home = Home::start().await;
    home.use_plan(80);

    home.office.state.brief.start_studies(None, StudyScope::All).unwrap();
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(home.studies(), [BriefStudy::Waiting, BriefStudy::Waiting]);

    home.office
        .state
        .brief
        .edit(Some("shop"), edit("We sell tea."))
        .unwrap();
    home.office.claude.set_next_answers(answers_about("We write a blog."));
    home.office
        .state
        .brief
        .start_study(Some("blog"), BriefAnswers::default())
        .unwrap();
    home.until("the blog is studied by itself", |home| home.has_brief("blog"))
        .await;

    assert_eq!(home.studies()[0], BriefStudy::Waiting);
    assert_eq!(home.overview("shop").brief.unwrap().text, "We sell tea.");
}

#[tokio::test]
async fn goes_on_after_a_restart_with_the_studies_that_were_left() {
    let home = Home::start().await;
    home.use_plan(10);
    home.office.claude.set_next_answers(answers_about(HANG));
    home.office.state.brief.start_studies(None, StudyScope::All).unwrap();
    home.until("the shop's study runs", |home| {
        matches!(home.studies()[0], BriefStudy::Running { .. })
    })
    .await;

    let home = home.restart(90);

    assert_eq!(home.studies(), [BriefStudy::Waiting, BriefStudy::Waiting]);
}

#[tokio::test]
async fn knows_no_repository_the_home_does_not_have() {
    let home = Home::start().await;

    let refused = home.office.state.brief.overview(Some("bakery"));

    assert_eq!(refused.unwrap_err().status, StatusCode::NOT_FOUND);
}
