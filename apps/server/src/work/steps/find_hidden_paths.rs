use std::path::{Path, PathBuf};

use crate::claude::find_claude_config_directory::find_claude_config_directory;
use crate::settings::environment::Environment;

const HIDDEN_IN_HOME: [&str; 13] = [
    ".ssh",
    ".aws",
    ".azure",
    ".config/gcloud",
    ".config/gh",
    ".docker/config.json",
    ".kube",
    ".gnupg",
    ".netrc",
    ".npmrc",
    ".cargo/credentials.toml",
    ".git-credentials",
    ".agent-office/offices",
];

/// Where this machine keeps what no agent at work alone may read: its keys and sign-ins, and the
/// checkouts people work in, whose ignored files hold secrets.
pub fn find_hidden_paths(environment: &Environment, checkouts: &[&Path]) -> Vec<PathBuf> {
    let home = environment.get("HOME").or_else(|| environment.get("USERPROFILE"));
    let credentials = find_claude_config_directory(environment).map(|directory| directory.join(".credentials.json"));

    checkouts
        .iter()
        .map(|checkout| checkout.canonicalize().unwrap_or_else(|_| checkout.to_path_buf()))
        .chain(
            home.into_iter()
                .flat_map(|home| HIDDEN_IN_HOME.map(|path| Path::new(home).join(path))),
        )
        .chain(credentials)
        .collect()
}
