use std::path::Path;

/// Whether a remote's address is a path relative to its repository, which a move breaks. As git does,
/// it takes a colon before any slash for a host's.
pub fn is_relative_address(url: &str) -> bool {
    let first_part = url.split('/').next().unwrap_or_default();

    !Path::new(url).is_absolute() && !first_part.contains(':')
}

#[cfg(test)]
mod tests {
    use super::is_relative_address;

    #[test]
    fn tells_a_relative_path_from_a_host() {
        for url in ["../shop.git", "./shop.git", "shop.git", "../odd:name/shop.git"] {
            assert!(is_relative_address(url), "{url}");
        }
        for url in [
            "/srv/shop.git",
            "https://git.example.com/shop",
            "git@git.example.com:o/shop.git",
        ] {
            assert!(!is_relative_address(url), "{url}");
        }
    }
}
