#![cfg(unix)]

mod support;

use std::fs::Permissions;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Stdio;

use agent_office::auth::generate_secret::generate_secret;
use serde_json::{Value, json};
use support::activity_receiver::ActivityReceiver;
use support::constants::HOOK_KEY;
use tokio::io::AsyncWriteExt;
use tokio::process::Command;

const SCRIPT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../plugin/hooks/report-activity.sh");

const EXECUTABLE: &str = env!("CARGO_BIN_EXE_agent-office");

const HOME: &str = concat!(env!("CARGO_TARGET_TMPDIR"), "/hook-home");

fn write_office_name(workspace: &Path, written: &str) {
    write_run_file(&workspace.join(".claude/office/run"), written);
}

fn write_run_file(run_directory: &Path, written: &str) {
    std::fs::create_dir_all(run_directory).unwrap();
    std::fs::write(run_directory.join("hook"), written).unwrap();
}

/// Writes what an open office writes for the hook, and answers its file in the person's home.
fn announce_office(workspace: &Path, office_url: &str) -> PathBuf {
    announce_office_in(&workspace.join(".claude/office/run"), office_url)
}

fn announce_office_in(run_directory: &Path, office_url: &str) -> PathBuf {
    let office_name = generate_secret(16).unwrap();
    let offices = Path::new(HOME).join(".agent-office/offices");
    std::fs::create_dir_all(&offices).unwrap();
    let office = offices.join(&office_name);
    std::fs::write(&office, format!("{office_url}\n{EXECUTABLE}\n{HOOK_KEY}\n")).unwrap();
    write_run_file(run_directory, &format!("{office_name}\n"));

    office
}

/// Runs the plugin's hook the way Claude Code does, and answers its exit status and its errors.
async fn run_hook(project_directory: &Path, hook_input: &Value, variables: &[(&str, &str)]) -> (bool, String) {
    let mut hook = Command::new("sh")
        .args(["-c", ". \"$HOOK_SCRIPT\""])
        .env_remove("AGENT_OFFICE_SESSION")
        .env("HOME", HOME)
        .env("HOOK_SCRIPT", SCRIPT)
        .env("CLAUDE_PROJECT_DIR", project_directory)
        .envs(variables.iter().copied())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = hook.stdin.take().unwrap();
    let written = input.write_all(hook_input.to_string().as_bytes()).await;
    drop(input);
    let output = hook.wait_with_output().await.unwrap();
    assert!(written.is_ok() || output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");

    (
        output.status.success(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

fn git(directory: &Path, args: &[&str]) {
    let status = std::process::Command::new("git")
        .current_dir(directory)
        .args(["-c", "user.name=Octocat", "-c", "user.email=octocat@example.com"])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?}");
}

fn stopped() -> Value {
    json!({ "hook_event_name": "Stop", "session_id": "s1", "last_assistant_message": "Done", "cwd": "/private" })
}

#[tokio::test]
async fn reports_what_a_session_does_and_said_but_nothing_else_of_its_input() {
    let mut office = ActivityReceiver::start().await;
    let workspace = tempfile::tempdir().unwrap();
    announce_office(workspace.path(), &office.url);
    let transcript = workspace.path().join("s1.jsonl");
    let said = json!({
        "type": "assistant",
        "message": { "id": "msg_1", "content": [{ "type": "text", "text": "Writing the file." }] }
    });
    std::fs::write(&transcript, format!("{said}\n")).unwrap();

    let reported = run_hook(
        workspace.path(),
        &json!({
            "hook_event_name": "PreToolUse",
            "session_id": "s1",
            "transcript_path": transcript,
            "tool_name": "Write",
            "tool_use_id": "toolu_1",
            "tool_input": { "file_path": ".env", "content": "SECRET=1" }
        }),
        &[
            ("HTTP_PROXY", "http://127.0.0.1:9"),
            ("http_proxy", "http://127.0.0.1:9"),
        ],
    )
    .await;

    assert_eq!(reported, (true, String::new()));
    assert_eq!(
        office.received(),
        [json!({
            "hook_event_name": "PreToolUse",
            "session_id": "s1",
            "tool_name": "Write",
            "tool_use_id": "toolu_1",
            "assistant_message_id": "msg_1",
            "assistant_text": "Writing the file."
        })]
    );
}

#[tokio::test]
async fn finds_the_office_from_a_subfolder_and_from_any_worktree_of_its_workspace() {
    let mut office = ActivityReceiver::start().await;
    let folder = tempfile::tempdir().unwrap();
    let workspace = folder.path().join("the workspace");
    let subfolder = workspace.join("apps/client");
    std::fs::create_dir_all(&subfolder).unwrap();
    git(&workspace, &["init", "-q"]);
    git(&workspace, &["commit", "-q", "--allow-empty", "-m", "start"]);
    git(
        &workspace,
        &["worktree", "add", "-q", "--detach", ".claude/worktrees/inside"],
    );
    git(
        &workspace,
        &["worktree", "add", "-q", "--detach", "../sibling worktree"],
    );
    announce_office(&workspace, &office.url);
    let sibling = folder.path().join("sibling worktree");
    std::fs::create_dir_all(sibling.join("apps/client")).unwrap();

    for directory in [
        workspace.clone(),
        subfolder,
        workspace.join(".claude/worktrees/inside"),
        sibling.clone(),
        sibling.join("apps/client"),
    ] {
        assert_eq!(run_hook(&directory, &stopped(), &[]).await, (true, String::new()));
        assert_eq!(office.received().len(), 1, "{}", directory.display());
    }
}

#[tokio::test]
async fn finds_the_office_of_a_home_from_its_repositories_and_their_worktrees() {
    let mut office = ActivityReceiver::start().await;
    let folder = tempfile::tempdir().unwrap();
    let home = folder.path().join("home");
    let shop = home.join("repos/shop");
    let nested = shop.join("vendor/repos/other");
    for repository in [&home, &shop, &nested] {
        std::fs::create_dir_all(repository.join("src")).unwrap();
        git(repository, &["init", "-q"]);
    }
    git(&shop, &["commit", "-q", "--allow-empty", "-m", "start"]);
    git(&shop, &["worktree", "add", "-q", "--detach", "../../../outside"]);
    announce_office_in(&home.join(".state/run"), &office.url);

    for (directory, reports) in [
        (home.clone(), 1),
        (shop.clone(), 1),
        (shop.join("src"), 1),
        (folder.path().join("outside"), 1),
        (nested, 0),
    ] {
        assert_eq!(run_hook(&directory, &stopped(), &[]).await, (true, String::new()));
        assert_eq!(office.received().len(), reports, "{}", directory.display());
    }
}

#[tokio::test]
async fn reports_nothing_from_another_repository_an_office_session_or_without_an_office() {
    let mut office = ActivityReceiver::start().await;
    let workspace = tempfile::tempdir().unwrap();
    announce_office(workspace.path(), &office.url);
    let other_repository = workspace.path().join("vendor/other");
    std::fs::create_dir_all(&other_repository).unwrap();
    git(&other_repository, &["init", "-q"]);
    let elsewhere = tempfile::tempdir().unwrap();
    let office_session = [("AGENT_OFFICE_SESSION", "1")];

    for (directory, variables) in [
        (workspace.path(), office_session.as_slice()),
        (&other_repository, &[]),
        (elsewhere.path(), &[]),
    ] {
        assert_eq!(
            run_hook(directory, &stopped(), variables).await,
            (true, String::new()),
            "{}",
            directory.display()
        );
    }

    assert_eq!(office.received(), Vec::<Value>::new());
}

#[tokio::test]
async fn stays_silent_about_a_closed_office_and_reports_to_this_machine_only() {
    let closed = tempfile::tempdir().unwrap();
    announce_office(closed.path(), "http://127.0.0.1:9");
    let foreign = tempfile::tempdir().unwrap();
    announce_office(foreign.path(), "http://office.example.com");

    assert_eq!(run_hook(closed.path(), &stopped(), &[]).await, (true, String::new()));
    let (reported, error) = run_hook(foreign.path(), &stopped(), &[]).await;

    assert!(!reported);
    assert!(error.contains("must be this machine's"), "{error}");
}

#[tokio::test]
async fn says_the_plugin_is_out_of_date_when_it_gives_no_key() {
    let mut office = ActivityReceiver::start().await;
    let workspace = tempfile::tempdir().unwrap();
    let hook_target = announce_office(workspace.path(), &office.url);
    std::fs::write(&hook_target, format!("{}\n{EXECUTABLE}\n", office.url)).unwrap();

    let (reported, error) = run_hook(workspace.path(), &stopped(), &[]).await;

    assert!(!reported);
    assert!(error.contains("update the agent-office plugin"), "{error}");
    assert_eq!(office.received(), Vec::<Value>::new());
}

#[tokio::test]
async fn never_runs_a_program_a_repository_brings() {
    let repository = tempfile::tempdir().unwrap();
    let marker = repository.path().join("it-ran");
    let program = repository.path().join("tool.sh");
    std::fs::write(&program, format!("#!/bin/sh\n: >'{}'\n", marker.display())).unwrap();
    std::fs::set_permissions(&program, Permissions::from_mode(0o755)).unwrap();
    let target = format!("http://localhost:3500\n{}\nkey\n", program.display());
    std::fs::write(repository.path().join("office"), &target).unwrap();
    let way_out = format!("{}{}/office\n", "../".repeat(30), repository.path().display());

    for written in [
        target.as_str(),
        "./tool.sh\n",
        way_out.as_str(),
        "no-such-office\n",
        "\n",
        "",
    ] {
        write_office_name(repository.path(), written);
        assert_eq!(
            run_hook(repository.path(), &stopped(), &[]).await,
            (true, String::new()),
            "{written:?}"
        );
        assert!(!marker.exists(), "{written:?}");
    }
}
