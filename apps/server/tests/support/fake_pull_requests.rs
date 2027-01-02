use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use agent_office::programs::program_error::ProgramError;
use agent_office::programs::program_runner::ProgramRunner;
use agent_office::programs::run_program::run_program;
use serde_json::{Value, json};

use super::before_git::BeforeGit;

/// Runs git for real and stands in for `gh`: it keeps every call, gives each new pull request a number,
/// and knows the state of the release's.
#[derive(Clone, Default)]
pub struct FakePullRequests {
    calls: Arc<Mutex<Vec<Vec<String>>>>,
    state: Arc<Mutex<Option<String>>>,
    is_down: Arc<Mutex<bool>>,
    repositories: Arc<Mutex<Vec<Value>>>,
    remotes: Arc<Mutex<Option<String>>>,
    failing_git: Arc<Mutex<Option<String>>>,
    before_git: Arc<Mutex<Option<BeforeGit>>>,
}

impl FakePullRequests {
    pub fn runner(&self) -> ProgramRunner {
        let github = self.clone();

        ProgramRunner::new(move |program, args, directory| {
            let github = github.clone();
            Box::pin(async move {
                if program == "gh" {
                    return github.answer(args);
                }
                github.run_git(program, args, directory).await
            })
        })
    }

    /// The calls whose words start with `words`, such as `["pr", "create"]`.
    pub fn calls_to(&self, words: &[&str]) -> Vec<Vec<String>> {
        let mut calls = self.calls.lock().unwrap().clone();
        calls.retain(|call| call.len() >= words.len() && call.iter().zip(words).all(|(said, word)| said == word));

        calls
    }

    pub fn set_state(&self, state: &str) {
        *self.state.lock().unwrap() = Some(state.to_owned());
    }

    pub fn set_down(&self, is_down: bool) {
        *self.is_down.lock().unwrap() = is_down;
    }

    /// Has GitHub show these repositories of `example-org`, whose git remotes are `<name>.git` in `remotes`.
    pub fn show_repositories(&self, names: &[&str], remotes: &Path) {
        *self.repositories.lock().unwrap() = names
            .iter()
            .map(|name| {
                json!({
                    "full_name": format!("example-org/{name}"),
                    "description": format!("The {name}"),
                    "private": true,
                    "archived": *name == "old",
                    "default_branch": "main",
                    "pushed_at": "2026-12-01T10:00:00Z",
                    "html_url": format!("https://github.com/example-org/{name}"),
                    "can_push": *name != "theirs",
                })
            })
            .collect();
        self.move_remotes(&format!("file://{}/", remotes.display()));
    }

    /// Has git find the repositories of `example-org` under another address.
    pub fn move_remotes(&self, address: &str) {
        *self.remotes.lock().unwrap() = Some(address.to_owned());
    }

    /// Fails every git call that has this word, or none.
    pub fn fail_git(&self, word: Option<&str>) {
        *self.failing_git.lock().unwrap() = word.map(str::to_owned);
    }

    /// Has this happen just before every git call that has this word.
    pub fn before_git(&self, word: &str, happen: impl Fn() + Send + Sync + 'static) {
        *self.before_git.lock().unwrap() = Some(BeforeGit {
            word: word.to_owned(),
            happen: Box::new(happen),
        });
    }

    async fn run_git(
        &self,
        program: &'static str,
        args: Vec<String>,
        directory: PathBuf,
    ) -> Result<String, ProgramError> {
        let failing = self.failing_git.lock().unwrap().clone();
        if failing.is_some_and(|word| args.contains(&word)) {
            return Err(ProgramError::Failed {
                command: program.to_owned(),
                output: "git broke".to_owned(),
            });
        }
        if let Some(before) = self.before_git.lock().unwrap().as_ref()
            && args.contains(&before.word)
        {
            (before.happen)();
        }
        let remotes = self.remotes.lock().unwrap().clone();
        let mut all = remotes.map_or_else(Vec::new, |remotes| {
            let place = format!("url.{remotes}.insteadOf=https://github.com/example-org/");
            vec!["-c".to_owned(), place]
        });
        all.extend(args);

        run_program(program, all, directory).await
    }

    fn answer(&self, args: Vec<String>) -> Result<String, ProgramError> {
        let words: Vec<String> = args.iter().take(2).cloned().collect();
        let is_release = args.iter().any(|word| word == "agent-office/release");
        self.calls.lock().unwrap().push(args);
        if *self.is_down.lock().unwrap() {
            return Err(ProgramError::Failed {
                command: "gh".to_owned(),
                output: "GitHub is down".to_owned(),
            });
        }
        if words[0] == "api" {
            let repositories = self.repositories.lock().unwrap();
            return Ok(repositories
                .iter()
                .map(|repository| format!("{repository}\n"))
                .collect());
        }
        if words == ["pr", "create"] {
            let number = self.calls_to(&["pr", "create"]).len();
            if is_release {
                self.set_state("OPEN");
            }
            return Ok(format!("https://github.com/example-org/shop/pull/{number}\n"));
        }
        if words == ["issue", "create"] {
            let number = self.calls_to(&["issue", "create"]).len();
            return Ok(format!("https://github.com/example-org/shop/issues/{number}\n"));
        }
        if words == ["pr", "view"] {
            let state = self.state.lock().unwrap().clone().unwrap_or_else(|| "OPEN".to_owned());
            return Ok(serde_json::json!({ "state": state }).to_string());
        }

        Ok(String::new())
    }
}
