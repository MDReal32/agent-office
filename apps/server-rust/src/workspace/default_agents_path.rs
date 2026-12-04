use super::constants::DEFAULT_AGENTS_PATH;

/// Where the agents' files are when `office.yml` doesn't say.
pub fn default_agents_path() -> String {
    DEFAULT_AGENTS_PATH.to_owned()
}
