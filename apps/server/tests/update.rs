mod support;

use std::path::Path;
use std::sync::Arc;

use agent_office::update::constants::{RETRY_SECONDS, SOURCE_FOLDER, UPDATE_NOTE_FILE_NAME};
use agent_office::update::settle_update::settle_update;
use agent_office::update::update_note::UpdateNote;
use agent_office::update::update_service::UpdateService;
use agent_office::work::chat::post_due_notes::post_due_notes;
use agent_office::work::steps::find_programs_in::find_programs_in;
use agent_office::workspace::update_config::UpdateConfig;
use futures_util::FutureExt;

use support::play_good_agent::play_good_agent;
use support::work_office::WorkOffice;

/// Makes a program that says which commit it is of, as the office's own build does.
const BUILD: &str = r#"mkdir -p out
printf '#!/bin/sh\necho "agent-office 1.0.0 (%s)"\n' "$AGENT_OFFICE_COMMIT" > out/office
chmod +x out/office"#;

fn office() -> WorkOffice {
    WorkOffice::start(Arc::new(|turn| play_good_agent(turn).boxed()))
}

fn updates(office: &WorkOffice, build: &str, running: &str) -> UpdateService {
    UpdateService {
        tools: office.state.work.tools.clone(),
        config: UpdateConfig {
            project: "shop".to_owned(),
            build: build.to_owned(),
            executable: "out/office".to_owned(),
        },
        running: Some(running.to_owned()),
    }
}

fn newest(office: &WorkOffice) -> String {
    office.remote(&["rev-parse", "main"]).trim().to_owned()
}

fn told(office: &WorkOffice) -> Vec<String> {
    office.pass_time(3600);
    post_due_notes(&office.state.work.tools).unwrap();

    office.chat().into_iter().map(|(_, text)| text).collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn builds_what_the_owner_merged_and_nothing_else() {
    let office = office();
    let updates = updates(&office, BUILD, &newest(&office));

    assert_eq!(updates.look().await.unwrap(), None, "it runs the newest version");

    office.owner_commits("notes.md", "A change\n");
    let update = updates.look().await.unwrap().unwrap();

    assert_eq!(update.commit, newest(&office));
    assert!(update.executable.is_file());
    assert_eq!(updates.look().await.unwrap(), None, "it was only just tried");
}

#[tokio::test(flavor = "multi_thread")]
async fn leaves_nothing_running_that_the_build_started() {
    let office = office();
    let updates = updates(
        &office,
        &format!("{BUILD}\nsleep 60 > /dev/null 2>&1 &"),
        &newest(&office),
    );
    office.owner_commits("notes.md", "A change\n");

    updates.look().await.unwrap().unwrap();

    let folder = &office.state.work.tools.repository_of("shop").unwrap().folder;
    assert!(find_programs_in(&folder.join(SOURCE_FOLDER)).await.is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn stays_on_a_version_newer_than_the_merged_one() {
    let office = office();
    let first = newest(&office);
    office.owner_commits("notes.md", "A change\n");
    let running = newest(&office);
    let updates = updates(&office, BUILD, &running);
    updates.look().await.unwrap();
    office.remote(&["update-ref", "refs/heads/main", &first]);

    assert_eq!(updates.look().await.unwrap(), None);
}

#[tokio::test(flavor = "multi_thread")]
async fn gives_a_version_up_that_cannot_be_built_and_says_so_once() {
    for build in [
        "exit 1",
        "mkdir -p out",
        "mkdir -p out; printf '#!/bin/sh\\necho 1.0.0\\n' > out/office; chmod +x out/office",
    ] {
        let office = office();
        let updates = updates(&office, build, &newest(&office));
        office.owner_commits("notes.md", "A change\n");

        for _ in 0..5 {
            assert_eq!(updates.look().await.unwrap(), None);
            office.pass_time(RETRY_SECONDS);
        }

        let told = told(&office);
        assert_eq!(told.len(), 1, "{told:?}");
        assert!(told[0].contains("couldn't build my newest version"), "{told:?}");
    }
}

fn leave_note(run_directory: &Path, commit: &str, has_failed: bool) {
    std::fs::create_dir_all(run_directory).unwrap();
    let note = UpdateNote {
        commit: commit.to_owned(),
        features: vec!["A cart that remembers".to_owned()],
        has_failed,
    };
    std::fs::write(
        run_directory.join(UPDATE_NOTE_FILE_NAME),
        serde_json::to_vec(&note).unwrap(),
    )
    .unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn tells_the_owner_once_what_the_new_version_brings() {
    let office = office();
    let run_directory = office.state.layout.run_directory.clone();
    leave_note(&run_directory, "abc", false);

    for _ in 0..2 {
        settle_update(&office.state.work.tools, &run_directory, Some("abc"), "shop").unwrap();
    }

    assert_eq!(
        told(&office),
        ["I've updated myself 🎉 New in this version:\n- A cart that remembers"]
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn does_not_try_a_version_again_that_did_not_open() {
    let office = office();
    let updates = updates(&office, BUILD, &newest(&office));
    office.owner_commits("notes.md", "A change\n");
    let run_directory = office.state.layout.run_directory.clone();
    leave_note(&run_directory, &newest(&office), true);

    settle_update(
        &office.state.work.tools,
        &run_directory,
        updates.running.as_deref(),
        "shop",
    )
    .unwrap();

    assert_eq!(updates.look().await.unwrap(), None);
    let told = told(&office);
    assert_eq!(told.len(), 1);
    assert!(told[0].contains("I'm back on the one before"), "{told:?}");
}
