#![cfg(unix)]

use std::fs::File;
use std::io::{Read, Write};
use std::os::fd::OwnedFd;
use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

use rustix::fs::{Mode, OFlags, open};
use rustix::io::{FdFlags, fcntl_setfd};
use rustix::pty::{OpenptFlags, grantpt, openpt, ptsname, unlockpt};

const CURSOR_QUESTION: &str = "\u{1b}[6n";
const CURSOR_ANSWER: &[u8] = b"\x1b[1;1R";

/// The program isn't told of the closing, as under a terminal that starts it in a session of its own.
#[test]
fn ends_when_its_terminal_is_closed_during_a_question() {
    let workspace = tempfile::tempdir().unwrap();
    std::fs::create_dir(workspace.path().join(".git")).unwrap();
    let terminal = openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY).unwrap();
    fcntl_setfd(&terminal, FdFlags::CLOEXEC).unwrap();
    grantpt(&terminal).unwrap();
    unlockpt(&terminal).unwrap();
    let name = ptsname(&terminal, Vec::new()).unwrap();
    let inside: OwnedFd = open(name, OFlags::RDWR | OFlags::NOCTTY, Mode::empty()).unwrap();
    let mut setup = Command::new(env!("CARGO_BIN_EXE_agent-office"))
        .arg("setup")
        .current_dir(workspace.path())
        .env("HOME", workspace.path())
        .stdin(Stdio::from(inside.try_clone().unwrap()))
        .stdout(Stdio::from(inside))
        .stderr(Stdio::null())
        .spawn()
        .unwrap();

    let mut terminal = File::from(terminal);
    let mut shown = String::new();
    let mut part = [0; 4096];
    while !shown.contains(CURSOR_QUESTION) {
        let length = terminal.read(&mut part).unwrap();
        shown.push_str(&String::from_utf8_lossy(&part[..length]));
    }
    terminal.write_all(CURSOR_ANSWER).unwrap();
    sleep(Duration::from_millis(500));
    assert_eq!(setup.try_wait().unwrap(), None, "setup waits for an answer: {shown}");
    drop(terminal);

    let closed = Instant::now();
    while setup.try_wait().unwrap().is_none() {
        if closed.elapsed() > Duration::from_secs(10) {
            setup.kill().unwrap();
            panic!("setup went on without its terminal");
        }
        sleep(Duration::from_millis(50));
    }
}
