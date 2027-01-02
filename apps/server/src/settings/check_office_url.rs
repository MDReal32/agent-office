use url::Url;

use crate::access::is_local_network_hostname::is_local_network_hostname;
use crate::access::is_loopback_hostname::is_loopback_hostname;

/// Checks the address the office runs at, and answers it without a path. It must be this machine's,
/// here or in the local network, since the office runs agents there, and plain HTTP, since the office
/// serves nothing else.
pub fn check_office_url(value: &str) -> Result<String, &'static str> {
    let is_this_machine = |hostname: &str| is_loopback_hostname(hostname) || is_local_network_hostname(hostname);
    let url = Url::parse(value)
        .ok()
        .filter(|url| url.scheme() == "http" || !url.host_str().is_none_or(is_this_machine))
        .ok_or("Give a full address, such as http://localhost:3500.")?;
    if !url.host_str().is_some_and(is_this_machine) {
        return Err(
            "The office runs agents on this machine, so its address must be this machine's: localhost, or its own in the local network, such as http://192.168.1.20:3500.",
        );
    }

    Ok(url.origin().ascii_serialization())
}

#[cfg(test)]
mod tests {
    use super::check_office_url;

    #[test]
    fn answers_the_address_alone() {
        for (value, expected) in [
            ("http://localhost:4100", "http://localhost:4100"),
            ("http://LOCALHOST:4100/office?x#y", "http://localhost:4100"),
            ("http://127.0.0.1:80/", "http://127.0.0.1"),
            ("http://[::1]:3500", "http://[::1]:3500"),
            ("http://192.168.1.20:3500/", "http://192.168.1.20:3500"),
        ] {
            assert_eq!(check_office_url(value).as_deref(), Ok(expected), "{value}");
        }
    }

    #[test]
    fn refuses_what_the_office_cannot_serve() {
        for value in [
            "",
            "localhost:3500",
            "https://localhost:3500",
            "https://192.168.1.20:3500",
            "ftp://localhost",
        ] {
            assert!(check_office_url(value).unwrap_err().starts_with("Give"), "{value}");
        }
        for value in [
            "http://office.example.com",
            "https://office.example.com",
            "http://8.8.8.8",
            "http://0.0.0.0:3500",
        ] {
            assert!(
                check_office_url(value).unwrap_err().starts_with("The office"),
                "{value}"
            );
        }
    }
}
