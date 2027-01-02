use super::is_bare_host::is_bare_host;

/// Checks the GitHub people sign in with, and answers it in lowercase.
pub fn check_github_host(value: &str) -> Result<String, &'static str> {
    let host = value.trim().to_lowercase();
    if !is_bare_host(&host) {
        return Err("Give the host alone, such as github.com or github.example.com, without https:// or a path.");
    }

    Ok(host)
}
