use super::constants::REPOSITORY_SEPARATOR;

/// What an agent or a room of a home's repository is called in the office, such as `shop:reviewer`, since
/// two repositories may have one of the same name. No repository on GitHub has the separator in its name.
pub fn repository_id(repository: &str, id: &str) -> String {
    format!("{repository}{REPOSITORY_SEPARATOR}{id}")
}
