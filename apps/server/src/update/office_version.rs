use std::sync::LazyLock;

use super::office_commit::OFFICE_COMMIT;

/// What `agent-office --version` says.
pub static OFFICE_VERSION: LazyLock<String> = LazyLock::new(|| {
    let version = env!("CARGO_PKG_VERSION");

    OFFICE_COMMIT.map_or_else(|| version.to_owned(), |commit| format!("{version} ({commit})"))
});
