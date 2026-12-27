use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::step_access::StepAccess;
use super::write_scope::WriteScope;
use crate::work::repository::constants::PROTECTED_PATHS;

/// The settings that hold an agent's commands in: they write only in the clone and the caches, outside the paths that
/// aren't the agent's, neither read nor write the `hidden` places, and reach only the hosts the project names.
/// Hiding a place alone isn't enough: Claude Code's sandbox lets commands write in folders of its own choice,
/// such as its temporary one, and a project may be in there.
/// Claude Code runs no command it can't hold in. It adds no line about itself to a commit either: how the
/// project writes its commits is the project's to say.
pub fn build_sandbox_settings(access: &StepAccess, hidden: &[PathBuf], caches: &Path) -> Value {
    let text = |path: &Path| path.to_string_lossy().into_owned();
    let protected: Vec<String> = match &access.writes {
        WriteScope::AllBut(paths) => paths.clone(),
        WriteScope::Only(_) | WriteScope::Nothing => PROTECTED_PATHS.map(str::to_owned).to_vec(),
    };
    let deny_read: Vec<String> = hidden.iter().map(|path| text(path)).collect();
    let deny_write: Vec<String> = protected
        .iter()
        .map(|path| text(&access.clone.join(path)))
        .chain(deny_read.iter().cloned())
        .collect();

    json!({
        "attribution": { "commit": "", "pr": "", "sessionUrl": false },
        "sandbox": {
            "enabled": true,
            "failIfUnavailable": true,
            "autoAllowBashIfSandboxed": true,
            "allowUnsandboxedCommands": false,
            "filesystem": { "allowWrite": [text(caches)], "denyWrite": deny_write, "denyRead": deny_read },
            "network": { "allowedDomains": access.domains, "allowLocalBinding": true }
        }
    })
}
