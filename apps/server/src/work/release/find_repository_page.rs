/// The page of a repository on GitHub, by the address git knows its remote by. A remote that is no
/// GitHub address, such as a folder, has none.
pub fn find_repository_page(remote_url: &str) -> Option<String> {
    let address = remote_url.trim().trim_end_matches('/').trim_end_matches(".git");
    let without_scheme = address
        .strip_prefix("https://")
        .or_else(|| address.strip_prefix("ssh://"));
    let (host, path) = match without_scheme {
        Some(rest) => rest.split_once('/')?,
        None => address.split_once(':')?,
    };
    let host = host.rsplit('@').next()?.split(':').next()?;
    let is_repository = path.split('/').filter(|part| !part.is_empty()).count() == 2;
    if !host.contains('.') || !is_repository {
        return None;
    }

    Some(format!("https://{host}/{path}"))
}

#[cfg(test)]
mod tests {
    use super::find_repository_page;

    #[test]
    fn reads_every_form_of_a_remote() {
        for url in [
            "git@github.com:example-org/shop.git",
            "https://github.com/example-org/shop",
            "https://someone@github.com/example-org/shop.git",
            "ssh://git@github.com:22/example-org/shop.git",
        ] {
            assert_eq!(
                find_repository_page(url).as_deref(),
                Some("https://github.com/example-org/shop"),
                "{url}"
            );
        }
        assert_eq!(find_repository_page("/tmp/example/remote.git"), None);
        assert_eq!(find_repository_page("../remote.git"), None);
    }
}
