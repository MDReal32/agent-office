use axum::http::{HeaderMap, header};
use url::Url;

use super::is_loopback_hostname::is_loopback_hostname;
use crate::settings::office_settings::OfficeSettings;

/// Whether a web page of another site sent a request. A browser names the page's origin with every
/// request it sends to another site, and `null` for a page that has none, such as a local file. Any
/// loopback origin is the office's own, since the page's dev server runs on a port of its own; in the
/// local network only the office's exact addresses are.
pub fn has_foreign_origin(headers: &HeaderMap, settings: &OfficeSettings) -> bool {
    let Some(origin) = headers.get(header::ORIGIN) else {
        return false;
    };
    let Some(origin) = origin.to_str().ok().and_then(|origin| Url::parse(origin).ok()) else {
        return true;
    };
    if origin.host_str().is_some_and(is_loopback_hostname) {
        return false;
    }

    !settings
        .urls()
        .any(|url| Url::parse(url).is_ok_and(|url| url.origin() == origin.origin()))
}

#[cfg(test)]
mod tests {
    use axum::http::{HeaderMap, HeaderValue, header};

    use super::has_foreign_origin;

    use crate::settings::environment::Environment;
    use crate::settings::office_settings::OfficeSettings;
    use crate::settings::resolve_office_settings::resolve_office_settings;
    use crate::settings::saved_settings::SavedSettings;

    fn in_the_network() -> OfficeSettings {
        OfficeSettings {
            network_urls: vec!["http://192.168.1.20:3500".to_owned()],
            ..resolve_office_settings(&SavedSettings::default(), &Environment::default()).unwrap()
        }
    }

    fn from_origin(origin: &'static str) -> bool {
        let mut headers = HeaderMap::new();
        headers.insert(header::ORIGIN, HeaderValue::from_static(origin));

        has_foreign_origin(&headers, &in_the_network())
    }

    #[test]
    fn takes_only_its_own_page_a_loopback_page_or_no_page_for_its_own() {
        assert!(!has_foreign_origin(&HeaderMap::new(), &in_the_network()));
        assert!(!from_origin("http://localhost:3500"));
        assert!(!from_origin("http://127.0.0.1:3000"));
        assert!(!from_origin("http://[::1]:3500"));
        assert!(!from_origin("http://192.168.1.20:3500"));
        assert!(from_origin("http://192.168.1.20:8080"));
        assert!(from_origin("https://192.168.1.20:3500"));
        assert!(from_origin("http://192.168.1.21:3500"));
        assert!(from_origin("https://attacker.example"));
        assert!(from_origin("http://localhost.attacker.example"));
        assert!(from_origin("null"));
    }
}
