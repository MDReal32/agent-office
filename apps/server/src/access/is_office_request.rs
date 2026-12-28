use axum::http::HeaderMap;
use url::Url;

use super::is_loopback_request::is_loopback_request;
use super::read_request_hostname::read_request_hostname;
use crate::settings::office_settings::OfficeSettings;

/// Whether a request names this machine or the host of one of the office's own addresses, which stops a web
/// page that rebinds its own domain to the office's address from reaching the office.
pub fn is_office_request(headers: &HeaderMap, settings: &OfficeSettings) -> bool {
    if is_loopback_request(headers) {
        return true;
    }
    let Some(hostname) = read_request_hostname(headers) else {
        return false;
    };

    settings
        .urls()
        .any(|url| Url::parse(url).is_ok_and(|url| url.host_str() == Some(hostname.as_str())))
}

#[cfg(test)]
mod tests {
    use axum::http::{HeaderMap, HeaderValue, header};

    use super::is_office_request;
    use crate::settings::environment::Environment;
    use crate::settings::office_settings::OfficeSettings;
    use crate::settings::resolve_office_settings::resolve_office_settings;
    use crate::settings::saved_settings::SavedSettings;

    fn open_at(office_url: &str, network_urls: &[&str]) -> OfficeSettings {
        OfficeSettings {
            office_url: office_url.to_owned(),
            network_urls: network_urls.iter().map(|url| (*url).to_owned()).collect(),
            ..resolve_office_settings(&SavedSettings::default(), &Environment::default()).unwrap()
        }
    }

    fn asks_for(host: &'static str, settings: &OfficeSettings) -> bool {
        let mut headers = HeaderMap::new();
        headers.insert(header::HOST, HeaderValue::from_static(host));

        is_office_request(&headers, settings)
    }

    #[test]
    fn takes_this_machine_and_the_offices_own_addresses_only() {
        let in_the_network = &open_at("http://192.168.1.20:3500", &[]);
        let on_this_machine = &open_at("http://localhost:3500", &[]);
        let on_both = &open_at(
            "http://localhost:3500",
            &["http://192.168.1.20:3500", "http://10.0.0.5:3500"],
        );

        assert!(asks_for("localhost:3500", in_the_network));
        assert!(asks_for("192.168.1.20:3500", in_the_network));
        assert!(!asks_for("192.168.1.21:3500", in_the_network));
        assert!(!asks_for("attacker.example", in_the_network));
        assert!(!asks_for("192.168.1.20:3500", on_this_machine));
        assert!(asks_for("192.168.1.20:3500", on_both) && asks_for("10.0.0.5:3500", on_both));
        assert!(!asks_for("10.0.0.6:3500", on_both) && !asks_for("attacker.example", on_both));
        assert!(!is_office_request(&HeaderMap::new(), in_the_network));
    }
}
