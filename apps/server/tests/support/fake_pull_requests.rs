use std::sync::{Arc, Mutex};

use agent_office::programs::program_error::ProgramError;
use agent_office::programs::program_runner::ProgramRunner;
use agent_office::programs::run_program::run_program;

/// Runs git for real and stands in for `gh`: it keeps every call, gives each new pull request a number,
/// and knows the state of the release's.
#[derive(Clone, Default)]
pub struct FakePullRequests {
    calls: Arc<Mutex<Vec<Vec<String>>>>,
    state: Arc<Mutex<Option<String>>>,
    is_down: Arc<Mutex<bool>>,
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
                run_program(program, args, directory).await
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
