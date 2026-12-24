mod support;

use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::process::{Command, Output};

use support::copy_test_workspace::copy_test_workspace;

fn free_port() -> u16 {
    TcpListener::bind("localhost:0").unwrap().local_addr().unwrap().port()
}

fn agent_office(workspace: &Path, port: u16, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_agent-office"))
        .args(args)
        .current_dir(workspace)
        .env("AGENT_OFFICE_URL", format!("http://localhost:{port}"))
        .env("AGENT_OFFICE_GITHUB_CLIENT_ID", "Iv1.test-app")
        .env("AGENT_OFFICE_GITHUB_CLIENT_SECRET", "test-app-secret")
        .output()
        .unwrap()
}

fn printed(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

fn answers(port: u16) -> bool {
    TcpStream::connect(("localhost", port)).is_ok()
}

#[test]
fn starts_the_office_in_the_background_once_and_stops_it() {
    let workspace = copy_test_workspace();
    let port = free_port();

    let started = agent_office(workspace.path(), port, &["start", "--no-open"]);
    let started_again = agent_office(workspace.path(), port, &["start", "--no-open"]);
    let in_the_terminal = agent_office(workspace.path(), port, &["--no-open"]);
    let was_open = answers(port);
    let stopped = agent_office(workspace.path(), port, &["stop"]);

    assert!(started.status.success(), "{}", printed(&started));
    assert!(printed(&started).contains(&format!("The office is open at http://localhost:{port}")));
    assert!(started_again.status.success() && printed(&started_again).contains("already open"));
    assert!(!in_the_terminal.status.success() && printed(&in_the_terminal).contains("already running"));
    assert!(was_open);
    assert!(stopped.status.success(), "{}", printed(&stopped));
    assert!(!answers(port));
    assert!(printed(&agent_office(workspace.path(), port, &["stop"])).contains("No office is running"));
}

#[test]
fn says_why_the_office_never_opened_and_leaves_nothing_running() {
    let workspace = copy_test_workspace();
    let taken = TcpListener::bind("localhost:0").unwrap();
    let port = taken.local_addr().unwrap().port();

    let started = agent_office(workspace.path(), port, &["start", "--no-open"]);

    assert!(!started.status.success());
    assert!(printed(&started).contains("can't listen on"), "{}", printed(&started));
    assert!(printed(&agent_office(workspace.path(), port, &["stop"])).contains("No office is running"));
}
