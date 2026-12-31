/// One thing the office wrote down, `time` being as it is in the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogEntry {
    pub time: String,
    pub level: String,
    pub text: String,
}

impl LogEntry {
    pub fn is_problem(&self) -> bool {
        matches!(self.level.as_str(), "WARN" | "ERROR")
    }
}
