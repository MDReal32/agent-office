use axum::http::HeaderMap;
use url::Url;

use super::is_loopback_request::is_loopback_request;
use super::read_request_hostname::read_request_hostname;

/// Whether a request names this machine or the host of the office's own address, which stops a web
/// page that rebinds its own domain to the office's address from reaching the office.
pub fn is_office_request(headers: &HeaderMap, office_url: &str) -> bool {
    if is_loopback_request(headers) {
        return true;
    }
    let office_url = Url::parse(office_url).ok();
    let office_hostname = office_url.as_ref().and_then(Url::host_str);

    office_hostname.is_some() && read_request_hostname(headers).as_deref() == office_hostname
}

#[cfg(test)]
mod tests {
    use axum::http::{HeaderMap, HeaderValue, header};

    use super::is_office_request;

    fn asks_for(host: &'static str, office_url: &str) -> bool {
        let mut headers = HeaderMap::new();
        headers.insert(header::HOST, HeaderValue::from_static(host));

        is_office_request(&headers, office_url)
    }

    #[test]
    fn takes_this_machine_and_the_offices_own_address_only() {
        let in_the_network = "http://192.168.1.20:3500";

        assert!(asks_for("localhost:3500", in_the_network));
        assert!(asks_for("192.168.1.20:3500", in_the_network));
        assert!(!asks_for("192.168.1.21:3500", in_the_network));
        assert!(!asks_for("attacker.example", in_the_network));
        assert!(!asks_for("192.168.1.20:3500", "http://localhost:3500"));
        assert!(!is_office_request(&HeaderMap::new(), in_the_network));
    }
}
