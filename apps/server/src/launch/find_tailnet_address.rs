use std::net::{IpAddr, Ipv6Addr};

/// The network every Tailscale device has an IPv6 address in, `fd7a:115c:a1e0::/48`.
const TAILNET_PREFIX: [u16; 3] = [0xfd7a, 0x115c, 0xa1e0];

/// This machine's IPv4 address among the owner's own Tailscale devices, from every interface's name and
/// addresses. Its IPv4 range alone doesn't tell, since internet providers and other VPNs use it too.
pub fn find_tailnet_address(addresses: &[(String, IpAddr)]) -> Option<IpAddr> {
    let (interface, _) = addresses
        .iter()
        .find(|(_, address)| matches!(address, IpAddr::V6(address) if is_in_tailnet(address)))?;

    addresses
        .iter()
        .find(|(name, address)| name == interface && address.is_ipv4())
        .map(|(_, address)| *address)
}

fn is_in_tailnet(address: &Ipv6Addr) -> bool {
    address.segments().starts_with(&TAILNET_PREFIX)
}

#[cfg(test)]
mod tests {
    use std::net::IpAddr;

    use super::find_tailnet_address;

    fn read(addresses: &[(&str, &str)]) -> Option<String> {
        let addresses: Vec<(String, IpAddr)> = addresses
            .iter()
            .map(|(name, address)| ((*name).to_owned(), address.parse().unwrap()))
            .collect();

        find_tailnet_address(&addresses).map(|address| address.to_string())
    }

    #[test]
    fn knows_tailscale_from_another_vpn_in_the_same_range() {
        let others = [("en0", "192.168.1.20"), ("utun7", "100.96.0.4"), ("utun7", "fe80::1")];
        let with_tailscale = [
            others.as_slice(),
            &[("utun6", "100.64.0.7"), ("utun6", "fd7a:115c:a1e0::7")],
        ]
        .concat();

        assert_eq!(read(&others), None);
        assert_eq!(read(&with_tailscale).as_deref(), Some("100.64.0.7"));
    }
}
