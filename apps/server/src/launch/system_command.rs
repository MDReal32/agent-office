/// A program of the system the office runs on, and its arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemCommand {
    pub command: &'static str,
    pub args: Vec<String>,
}
