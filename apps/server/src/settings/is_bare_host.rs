use url::Url;

/// Whether `value` is a host name, with an optional port, and nothing else: no scheme, path, query or
/// credentials.
pub fn is_bare_host(value: &str) -> bool {
    let Ok(url) = Url::parse(&format!("https://{value}")) else {
        return false;
    };
    let Some(host) = url.host_str() else {
        return false;
    };
    let host = match url.port() {
        Some(port) => format!("{host}:{port}"),
        None => host.to_owned(),
    };

    host == value
}

#[cfg(test)]
mod tests {
    use super::is_bare_host;

    #[test]
    fn takes_a_host_with_or_without_a_port() {
        for value in ["github.com", "github.example.com", "github.example.com:8443"] {
            assert!(is_bare_host(value), "{value}");
        }
    }

    #[test]
    fn refuses_anything_more_than_a_host() {
        for value in [
            "https://github.com",
            "github.com/org",
            "user@github.com",
            "github.com?x=1",
            "",
        ] {
            assert!(!is_bare_host(value), "{value}");
        }
    }
}
