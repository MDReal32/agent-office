use std::path::Path;

use super::run_git::run_git;
use crate::database::constants::{DATABASE_FILE_NAME, DATABASE_FILE_SUFFIXES};
use crate::programs::program_error::ProgramError;
use crate::programs::program_runner::ProgramRunner;

/// All git says about a checkout: its commit and branch, every staged, changed and untracked file, and
/// the stashes. The office's database is left out, for it moves elsewhere.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckoutState {
    status: Vec<String>,
    stashes: String,
}

impl CheckoutState {
    pub async fn read(programs: &ProgramRunner, checkout: &Path) -> Result<Self, ProgramError> {
        let status = run_git(
            programs,
            &[
                "--no-optional-locks",
                "status",
                "--porcelain=v2",
                "--branch",
                "--untracked-files=all",
            ],
            checkout,
        )
        .await?;
        let is_database = |line: &str| {
            DATABASE_FILE_SUFFIXES
                .iter()
                .any(|suffix| line.ends_with(&format!(" {DATABASE_FILE_NAME}{suffix}")))
        };

        Ok(Self {
            status: status
                .lines()
                .filter(|line| !is_database(line))
                .map(str::to_owned)
                .collect(),
            stashes: run_git(programs, &["stash", "list"], checkout).await?,
        })
    }

    pub fn has_commit(&self) -> bool {
        !self.status.iter().any(|line| line == "# branch.oid (initial)")
    }

    /// The lines that only one of the two states has.
    pub fn difference(&self, after: &Self) -> String {
        let only_in = |one: &Self, other: &Self, mark: &str| -> Vec<String> {
            one.status
                .iter()
                .chain([&one.stashes])
                .filter(|line| !other.status.contains(line) && **line != other.stashes)
                .map(|line| format!("{mark} {line}"))
                .collect()
        };

        [only_in(self, after, "-"), only_in(after, self, "+")]
            .concat()
            .join("\n")
    }
}
