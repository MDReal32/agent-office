/// Why a program's run gave the office nothing to use. `command` is the program with its arguments.
#[derive(Debug, thiserror::Error)]
pub enum ProgramError {
    #[error("{command} couldn't be run: {source}")]
    Start { command: String, source: std::io::Error },
    #[error("{command} failed: {output}")]
    Failed { command: String, output: String },
}
