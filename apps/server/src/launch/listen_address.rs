use url::Url;

/// Where the server listens for an office address: its host and port, `localhost:3500` for
/// `http://localhost:3500`, or the scheme's own port when the address names none.
pub fn listen_address(office_url: &str) -> Option<String> {
    let url = Url::parse(office_url).ok()?;
    let port = url.port_or_known_default()?;

    Some(format!("{}:{port}", url.host_str()?))
}

#[cfg(test)]
mod tests {
    use super::listen_address;

    #[test]
    fn listens_on_the_address_host_and_port() {
        assert_eq!(
            listen_address("http://localhost:3500").as_deref(),
            Some("localhost:3500")
        );
        assert_eq!(listen_address("http://[::1]:4100").as_deref(), Some("[::1]:4100"));
        assert_eq!(listen_address("http://127.0.0.1").as_deref(), Some("127.0.0.1:80"));
    }
}
