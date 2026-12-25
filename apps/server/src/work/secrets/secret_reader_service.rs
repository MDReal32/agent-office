use std::path::PathBuf;
use std::sync::Arc;

use super::read_env_value::read_env_value;
use crate::programs::constants::GIT;
use crate::programs::program_runner::ProgramRunner;
use crate::settings::environment::Environment;

const ENV_FILE: &str = ".env";

/// Reads a secret by its name from the office's environment, or from the workspace's `.env`, which
/// counts only while git ignores it.
#[derive(Debug, Clone)]
pub struct SecretReaderService {
    pub environment: Arc<Environment>,
    pub workspace_root: Arc<PathBuf>,
    pub programs: ProgramRunner,
}

impl SecretReaderService {
    pub async fn read(&self, name: &str) -> Option<String> {
        if let Some(value) = self.environment.get(name).filter(|value| !value.trim().is_empty()) {
            return Some(value.trim().to_owned());
        }
        let text = std::fs::read_to_string(self.workspace_root.join(ENV_FILE)).ok()?;
        let value = read_env_value(&text, name)?;
        let is_ignored = self
            .programs
            .run(GIT, &["check-ignore", "--quiet", ENV_FILE], &self.workspace_root)
            .await
            .is_ok();
        if !is_ignored {
            tracing::warn!(name, "a secret in .env isn't used, because git doesn't ignore the file");
            return None;
        }

        Some(value)
    }
}
