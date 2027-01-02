use std::collections::HashMap;

/// The process's environment variables, passed in rather than read where they're used, so a test
/// gives its own.
pub type Environment = HashMap<String, String>;
