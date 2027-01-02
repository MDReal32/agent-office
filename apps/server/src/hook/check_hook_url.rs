use url::Url;

use crate::access::is_loopback_hostname::is_loopback_hostname;
use crate::settings::check_office_url::check_office_url;

/// Checks the address the hook reports to, which is always on this machine: prompts and replies never
/// go over the network.
pub fn check_hook_url(value: &str) -> Result<String, &'static str> {
    let office_url = check_office_url(value)?;
    let is_loopback = Url::parse(&office_url).is_ok_and(|url| url.host_str().is_some_and(is_loopback_hostname));

    is_loopback
        .then_some(office_url)
        .ok_or("The hook reports only on this machine, such as to http://localhost:3500.")
}

#[cfg(test)]
mod tests {
    use super::check_hook_url;

    #[test]
    fn stays_on_this_machine() {
        assert_eq!(
            check_hook_url("http://localhost:3500").as_deref(),
            Ok("http://localhost:3500")
        );
        assert!(check_hook_url("http://192.168.1.20:3500").is_err());
        assert!(check_hook_url("http://office.example.com").is_err());
    }
}
