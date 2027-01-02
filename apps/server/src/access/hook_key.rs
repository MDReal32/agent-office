use std::fmt;

use super::constants::HOOK_KEY_BYTES;
use crate::auth::generate_secret::generate_secret;
use crate::auth::hash_secret::hash_secret;

/// What the plugin's hook shows the office with every report, drawn anew each time the office starts.
/// The hook reads it from a file in the workspace's run folder that only the person running the office
/// can read, so nobody else on the machine can report activity in a session's name.
#[derive(Clone)]
pub struct HookKey(String);

impl HookKey {
    pub fn generate() -> Result<Self, getrandom::Error> {
        generate_secret(HOOK_KEY_BYTES).map(Self)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Compares the keys' hashes, so how long it takes tells nothing about the key.
    pub fn matches(&self, shown: &str) -> bool {
        hash_secret(shown) == hash_secret(&self.0)
    }
}

impl fmt::Debug for HookKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("HookKey")
    }
}

#[cfg(test)]
mod tests {
    use super::HookKey;

    #[test]
    fn matches_itself_only_and_keeps_out_of_the_log() {
        let key = HookKey::generate().unwrap();

        assert!(key.matches(key.as_str()));
        assert!(!key.matches(""));
        assert!(!key.matches(HookKey::generate().unwrap().as_str()));
        assert!(!format!("{key:?}").contains(key.as_str()));
    }
}
