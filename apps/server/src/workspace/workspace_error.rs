use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum WorkspaceError {
    #[error(
        "no workspace at or above {}: no folder holds .claude/office/office.yml; run `agent-office setup` to set one up",
        .0.display()
    )]
    NotFound(PathBuf),
    #[error(
        "a repository is being moved or connected in {} right now, or that was cut short. If it was, run `agent-office` there: it puts everything back first.",
        .0.display()
    )]
    Migrating(PathBuf),
    #[error("the workspace has no office config: {} is missing", .0.display())]
    ConfigNotFound(PathBuf),
    #[error("the office config {} is invalid: {problem}", .config_file.display())]
    ConfigInvalid { config_file: PathBuf, problem: String },
}
