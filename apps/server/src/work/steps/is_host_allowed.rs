/// Whether a host is one of `allowed`, where `*.example.org` stands for every host under it.
pub fn is_host_allowed(host: &str, allowed: &[String]) -> bool {
    let host = host.to_lowercase();

    allowed.iter().any(|pattern| {
        let pattern = pattern.to_lowercase();
        pattern
            .strip_prefix("*.")
            .map_or(host == pattern, |parent| host.ends_with(&format!(".{parent}")))
    })
}
