use std::time::Duration;

/// How often the office looks again at whether a writer's held requests may start, besides whenever
/// someone starts or stops working.
pub const WRITER_RECHECK_INTERVAL: Duration = Duration::from_secs(15);

/// The tools that write the file at `FILE_PATH_INPUT`, which a writer may use only inside its paths.
pub const WRITER_FILE_TOOLS: [&str; 3] = ["Edit", "Write", "MultiEdit"];

pub const FILE_PATH_INPUT: &str = "file_path";

pub const NOTEBOOK_TOOL: &str = "NotebookEdit";

pub const NOTEBOOK_PATH_INPUT: &str = "notebook_path";

pub const SHELL_TOOL: &str = "Bash";

/// What a writer's command may not hold besides `&&`: command substitution, redirection and
/// background jobs.
pub const SHELL_FORBIDDEN_TEXT: [&str; 5] = ["$(", "`", ">", "<", "&"];

/// What an unquoted heredoc's text would have the shell run or replace.
pub const HEREDOC_EXPANSIONS: [&str; 3] = ["$(", "`", "${"];
