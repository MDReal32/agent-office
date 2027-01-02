use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use agent_office::claude::claude_project_folder_name::claude_project_folder_name;
use agent_office::launch::find_work_directory::find_work_directory;
use agent_office::reading::constants::NO_BUILDER_RUNS;
use agent_office::work::prompts::constants::BUILD_PROMPT_OPENING;
use agent_office::workspace::constants::OFFICE_CONFIG_FILE;
use jiff::tz::TimeZone;
use jiff::{SignedDuration, Timestamp};
use serde_json::{Value, json};
use tempfile::TempDir;

/// A workspace, a home folder and a Claude Code configuration in it, all in one folder the test removes.
struct Machine {
    _folder: TempDir,
    workspace: PathBuf,
    home: PathBuf,
}

impl Machine {
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path().canonicalize().unwrap();
        let workspace = root.join("workspace");
        let config = workspace.join(OFFICE_CONFIG_FILE);
        fs::create_dir_all(config.parent().unwrap()).unwrap();
        fs::write(config, "coordinator:\n  agent: coordinator\n").unwrap();
        let home = root.join("home");
        fs::create_dir_all(home.join(".claude/projects")).unwrap();

        Self {
            _folder: folder,
            workspace,
            home,
        }
    }

    fn shared_clone_sessions(&self, project: &str) -> PathBuf {
        let clone = find_work_directory(&self.workspace, &self.home)
            .join(project)
            .join("tasks/shared");
        fs::create_dir_all(&clone).unwrap();

        self.home
            .join(".claude/projects")
            .join(claude_project_folder_name(&clone))
    }

    fn run(&self, folder: &Path, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_agent-office"))
            .arg("reading")
            .args(args)
            .current_dir(folder)
            .env("HOME", &self.home)
            .env("TZ", "UTC")
            .env_remove("USERPROFILE")
            .env_remove("CLAUDE_CONFIG_DIR")
            .output()
            .unwrap()
    }
}

fn write_session(folder: &Path, name: &str, entries: &[Value]) {
    fs::create_dir_all(folder).unwrap();
    let lines: Vec<String> = entries.iter().map(Value::to_string).collect();
    fs::write(folder.join(name), lines.join("\n")).unwrap();
}

fn prompt(text: &str, started: Timestamp) -> Value {
    json!({ "type": "user", "message": { "role": "user", "content": text }, "timestamp": started.to_string() })
}

fn calls(tools: &[(&str, &str)]) -> Value {
    let blocks: Vec<Value> = tools
        .iter()
        .map(|(name, file)| json!({ "type": "tool_use", "id": file, "name": name, "input": { "file_path": file } }))
        .collect();

    json!({ "type": "assistant", "message": { "role": "assistant", "content": blocks } })
}

fn results(contents: &[&str]) -> Value {
    let blocks: Vec<Value> = contents
        .iter()
        .map(|content| json!({ "type": "tool_result", "tool_use_id": "1", "content": content }))
        .collect();

    json!({ "type": "user", "message": { "role": "user", "content": blocks } })
}

fn ago(days: i64) -> Timestamp {
    Timestamp::now() - SignedDuration::from_hours(days * 24 + 1)
}

fn day_of(started: Timestamp) -> String {
    started.to_zoned_datetime(TimeZone::UTC).date().to_string()
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).unwrap()
}

#[test]
fn describes_the_command_and_how_many_days_it_looks_back() {
    let machine = Machine::new();

    let help = machine.run(&machine.workspace, &["--help"]);

    assert!(help.status.success());
    let text = stdout(&help);
    assert!(text.contains("transcripts Claude Code keeps"), "{text}");
    assert!(text.contains("--days <DAYS>"), "{text}");
    assert!(text.contains("How many days back to look"), "{text}");
    assert!(text.contains("[default: 30]"), "{text}");
}

#[test]
fn counts_the_builder_runs_of_the_days_it_looks_back_by_project_and_day() {
    let machine = Machine::new();
    let sessions = machine.shared_clone_sessions("shop");
    let brief = format!("{BUILD_PROMPT_OPENING} Show the list");
    let today = ago(0);
    let long_ago = ago(40);
    write_session(
        &sessions,
        "changed.jsonl",
        &[
            prompt(&brief, today),
            calls(&[("Read", "/shop/a.rs"), ("Read", "/shop/b.rs"), ("Grep", "/shop")]),
            results(&["abc", "de"]),
            calls(&[("Edit", "/shop/a.rs")]),
            calls(&[("Read", "/shop/c.rs")]),
            results(&["a secret line of a file"]),
        ],
    );
    write_session(
        &sessions,
        "unchanged.jsonl",
        &[
            prompt(&brief, today),
            calls(&[("Read", "/shop/a.rs")]),
            results(&["abcdef"]),
        ],
    );
    write_session(
        &sessions,
        "old.jsonl",
        &[prompt(&brief, long_ago), calls(&[("Write", "/shop/d.rs")])],
    );
    write_session(
        &sessions,
        "review.jsonl",
        &[prompt("Review the change on your branch.", today)],
    );
    fs::write(sessions.join("broken.jsonl"), b"\xff").unwrap();
    let recent = format!(
        "shop on {}: 2 builder runs (1 ended without a change). Before the first change: a median of 2 files, 3 calls and 29 characters.",
        day_of(today)
    );
    let old = format!(
        "shop on {}: 1 builder run. Before the first change: a median of 0 files, 0 calls and 24 characters.",
        day_of(long_ago)
    );
    let skipped = "1 transcript couldn't be read and was skipped.";

    let last_month = machine.run(&machine.workspace, &[]);
    let two_months = machine.run(&machine.workspace, &["--days", "60"]);

    assert!(last_month.status.success(), "{}", stderr(&last_month));
    assert_eq!(stdout(&last_month), format!("{recent}\n{skipped}\n"));
    assert!(two_months.status.success(), "{}", stderr(&two_months));
    assert_eq!(stdout(&two_months), format!("{old}\n{recent}\n{skipped}\n"));
}

#[test]
fn says_so_when_claude_code_keeps_no_builder_run_of_the_office() {
    let machine = Machine::new();
    write_session(
        &machine.shared_clone_sessions("shop"),
        "review.jsonl",
        &[prompt("Review the change on your branch.", ago(0))],
    );
    write_session(
        &machine.home.join(".claude/projects/-elsewhere"),
        "build.jsonl",
        &[prompt(&format!("{BUILD_PROMPT_OPENING} Show the list"), ago(0))],
    );

    let answered = machine.run(&machine.workspace, &[]);

    assert!(answered.status.success(), "{}", stderr(&answered));
    assert_eq!(stdout(&answered), format!("{NO_BUILDER_RUNS}\n"));
}

#[test]
fn refuses_in_one_sentence_without_claude_codes_configuration() {
    let machine = Machine::new();
    fs::remove_dir_all(machine.home.join(".claude")).unwrap();

    let refused = machine.run(&machine.workspace, &[]);

    assert!(!refused.status.success());
    assert_eq!(stdout(&refused), "");
    assert_eq!(
        stderr(&refused),
        "Claude Code's configuration folder isn't there: it is the folder CLAUDE_CONFIG_DIR names, or else .claude in your home folder\n"
    );
}

#[test]
fn refuses_in_one_sentence_outside_an_office_workspace() {
    let machine = Machine::new();

    let refused = machine.run(&machine.home, &[]);

    assert!(!refused.status.success());
    assert_eq!(stdout(&refused), "");
    let said = stderr(&refused);
    assert_eq!(said.lines().count(), 1, "{said}");
    assert!(said.starts_with("no workspace at or above"), "{said}");
}

#[test]
fn refuses_to_look_back_no_days() {
    let machine = Machine::new();

    let refused = machine.run(&machine.workspace, &["--days", "0"]);

    assert!(!refused.status.success());
    assert_eq!(stdout(&refused), "");
}
