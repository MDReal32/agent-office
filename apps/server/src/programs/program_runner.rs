use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use futures_util::future::BoxFuture;

use super::program_error::ProgramError;

type RunProgram =
    dyn Fn(&'static str, Vec<String>, PathBuf) -> BoxFuture<'static, Result<String, ProgramError>> + Send + Sync;

/// Runs a program in a folder and answers what it printed, trimmed: the machine's own when the office
/// runs, a stand-in in the tests.
#[derive(Clone)]
pub struct ProgramRunner {
    run: Arc<RunProgram>,
}

impl ProgramRunner {
    pub fn new(
        run: impl Fn(&'static str, Vec<String>, PathBuf) -> BoxFuture<'static, Result<String, ProgramError>>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        Self { run: Arc::new(run) }
    }

    pub fn run(
        &self,
        program: &'static str,
        args: &[&str],
        directory: &Path,
    ) -> BoxFuture<'static, Result<String, ProgramError>> {
        let args = args.iter().map(|&arg| arg.to_owned()).collect();

        (self.run)(program, args, directory.to_path_buf())
    }
}

impl fmt::Debug for ProgramRunner {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("ProgramRunner")
    }
}
