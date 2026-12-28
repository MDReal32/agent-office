use std::net::IpAddr;

use url::Url;

/// The office's further addresses in the local network: one for each of the machine's `addresses`
/// there and the one among its owner's Tailscale devices, at the office's port. An address the internet
/// can reach is none, and `office_url` isn't said again.
pub fn build_network_urls(
    office_url: &str,
    addresses: impl IntoIterator<Item = IpAddr>,
    tailnet_address: Option<IpAddr>,
) -> Vec<String> {
    let Ok(office_url) = Url::parse(office_url) else {
        return Vec::new();
    };

    addresses
        .into_iter()
        .filter(|address| matches!(address, IpAddr::V4(address) if address.is_private()))
        .chain(tailnet_address)
        .filter_map(|address| {
            let mut url = office_url.clone();
            url.set_ip_host(address).ok()?;

            (url.origin() != office_url.origin()).then(|| url.origin().ascii_serialization())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::build_network_urls;

    #[test]
    fn names_only_the_machines_other_addresses_in_the_local_network() {
        let addresses = ["127.0.0.1", "::1", "192.168.1.20", "fe80::1", "203.0.113.7", "10.0.0.5"]
            .map(|address| address.parse().unwrap());

        assert_eq!(
            build_network_urls("http://localhost:3500", addresses, "100.64.0.7".parse().ok()),
            [
                "http://192.168.1.20:3500",
                "http://10.0.0.5:3500",
                "http://100.64.0.7:3500"
            ]
        );
        assert_eq!(
            build_network_urls("http://192.168.1.20:3500", addresses, None),
            ["http://10.0.0.5:3500"]
        );
    }
}
