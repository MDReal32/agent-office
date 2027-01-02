use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use agent_office::programs::program_error::ProgramError;
use agent_office::programs::program_runner::ProgramRunner;

use tempfile::TempDir;

use super::copy_test_workspace::copy_directory;

pub const PULL_REQUEST_URL: &str = "https://github.com/example-org/workspace/pull/7";

/// Stands in for git and `gh`: it keeps every call, and answers as a clean, pushed checkout of `main`
/// whose worktrees are copies of the workspace and whose pull request is open.
#[derive(Clone)]
pub struct FakePrograms {
    calls: Arc<Mutex<Vec<Vec<String>>>>,
    checkout_status: Arc<Mutex<String>>,
    pull_request_state: Arc<Mutex<String>>,
    failing: Arc<Mutex<Option<String>>>,
    committed: Arc<Mutex<Option<Arc<TempDir>>>>,
}

impl Default for FakePrograms {
    fn default() -> Self {
        Self {
            calls: Arc::default(),
            checkout_status: Arc::new(Mutex::new("## main...origin/main".to_owned())),
            pull_request_state: Arc::new(Mutex::new("OPEN".to_owned())),
            failing: Arc::default(),
            committed: Arc::default(),
        }
    }
}

impl FakePrograms {
    pub fn runner(&self) -> ProgramRunner {
        let fake = self.clone();

        ProgramRunner::new(move |program, args, directory| {
            let answer = fake.answer(program, &args, &directory);
            Box::pin(async move { answer })
        })
    }

    pub fn calls(&self) -> Vec<Vec<String>> {
        self.calls.lock().unwrap().clone()
    }

    /// The calls whose words start with `words`, such as `["git", "push"]`.
    pub fn calls_to(&self, words: &[&str]) -> Vec<Vec<String>> {
        self.calls()
            .into_iter()
            .filter(|call| call.len() >= words.len() && call.iter().zip(words).all(|(said, word)| said == word))
            .collect()
    }

    pub fn set_checkout_status(&self, status: &str) {
        *self.checkout_status.lock().unwrap() = status.to_owned();
    }

    pub fn set_pull_request_state(&self, state: &str) {
        *self.pull_request_state.lock().unwrap() = state.to_owned();
    }

    /// Fails every call that starts with `words`, such as `git push`.
    pub fn fail(&self, words: &str) {
        *self.failing.lock().unwrap() = Some(words.to_owned());
    }

    /// A file as the last commit has it.
    pub fn read_committed(&self, path: &str) -> String {
        let committed = self.committed.lock().unwrap().clone().expect("nothing was committed");

        std::fs::read_to_string(committed.path().join(path)).unwrap()
    }

    fn answer(&self, program: &str, args: &[String], directory: &Path) -> Result<String, ProgramError> {
        let mut call = vec![program.to_owned()];
        call.extend(args.iter().cloned());
        let command = call.join(" ");
        self.calls.lock().unwrap().push(call);
        let failing = self.failing.lock().unwrap().clone();
        if failing.is_some_and(|words| command.starts_with(&words)) {
            return Err(ProgramError::Failed {
                command,
                output: "it broke".to_owned(),
            });
        }
        let words: Vec<&str> = args.iter().map(String::as_str).collect();
        match (program, words.as_slice()) {
            ("git", ["status", ..]) => Ok(self.checkout_status.lock().unwrap().clone()),
            ("git", ["log", ..]) => Ok("2026-12-01 feat: sell tea by the box".to_owned()),
            ("git", ["symbolic-ref", ..]) => Ok("origin/main".to_owned()),
            ("git", ["worktree", "add", "-b", _, worktree, _]) => {
                copy_directory(directory, &PathBuf::from(worktree));
                Ok(String::new())
            }
            ("git", ["worktree", "remove", "--force", worktree]) => {
                std::fs::remove_dir_all(worktree).unwrap();
                Ok(String::new())
            }
            ("git", ["commit", ..]) => {
                let committed = tempfile::tempdir().unwrap();
                copy_directory(directory, committed.path());
                *self.committed.lock().unwrap() = Some(Arc::new(committed));
                Ok(String::new())
            }
            ("gh", ["pr", "create", ..]) => Ok(PULL_REQUEST_URL.to_owned()),
            ("gh", ["pr", "view", ..]) => Ok(self.pull_request_state.lock().unwrap().clone()),
            _ => Ok(String::new()),
        }
    }
}

impl fmt::Debug for FakePrograms {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("FakePrograms")
            .field("calls", &self.calls)
            .finish_non_exhaustive()
    }
}
