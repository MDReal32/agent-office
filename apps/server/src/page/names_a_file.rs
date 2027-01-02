/// Whether a path is a file's, such as `/assets/index.js`, rather than one of the page's own routes,
/// whose names carry no extension.
pub fn names_a_file(path: &str) -> bool {
    path.rsplit('/').next().is_some_and(|name| name.contains('.'))
}

#[cfg(test)]
mod tests {
    use super::names_a_file;

    #[test]
    fn tells_a_file_from_a_route() {
        assert!(names_a_file("/assets/index.js"));
        assert!(names_a_file("/favicon.ico"));
        assert!(!names_a_file("/"));
        assert!(!names_a_file("/ooauth2/callback/github"));
        assert!(!names_a_file("/v1.2/about"));
    }
}
