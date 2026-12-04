use url::Url;

/// The host name a request's `Host` header names, without its port, or None when it names none.
pub fn read_hostname(host_header: Option<&str>) -> Option<String> {
    let url = Url::parse(&format!("http://{}", host_header?)).ok()?;
    url.host_str().map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::read_hostname;

    #[test]
    fn reads_the_host_name_without_its_port() {
        assert_eq!(read_hostname(Some("localhost:3500")).as_deref(), Some("localhost"));
        assert_eq!(read_hostname(Some("[::1]:3500")).as_deref(), Some("[::1]"));
        assert_eq!(
            read_hostname(Some("attacker.example")).as_deref(),
            Some("attacker.example")
        );
        assert_eq!(read_hostname(None), None);
    }
}
