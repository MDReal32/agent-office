use url::Url;

use crate::access::is_loopback_hostname::is_loopback_hostname;

/// The office's address for the programs on this machine, which never report over the network.
pub fn find_local_url(office_url: &str) -> String {
    let Ok(url) = Url::parse(office_url) else {
        return office_url.to_owned();
    };
    if url.host_str().is_none_or(is_loopback_hostname) {
        return office_url.to_owned();
    }

    url.port().map_or_else(
        || "http://localhost".to_owned(),
        |port| format!("http://localhost:{port}"),
    )
}

#[cfg(test)]
mod tests {
    use super::find_local_url;

    #[test]
    fn stays_on_this_machine() {
        for (office_url, expected) in [
            ("http://localhost:3500", "http://localhost:3500"),
            ("http://127.0.0.1:4100", "http://127.0.0.1:4100"),
            ("http://192.168.1.20:3500", "http://localhost:3500"),
            ("http://192.168.1.20", "http://localhost"),
        ] {
            assert_eq!(find_local_url(office_url), expected);
        }
    }
}
