use std::net::Ipv4Addr;

/// Whether a host is an address of the network around this machine, such as `192.168.1.20`, which the
/// internet can't reach. A name is none: whoever answers for it could change what it stands for.
pub fn is_local_network_hostname(hostname: &str) -> bool {
    hostname.parse::<Ipv4Addr>().is_ok_and(|address| address.is_private())
}

#[cfg(test)]
mod tests {
    use super::is_local_network_hostname;

    #[test]
    fn takes_only_an_address_of_a_private_network() {
        for hostname in ["192.168.1.20", "10.0.0.4", "172.16.0.1"] {
            assert!(is_local_network_hostname(hostname), "{hostname}");
        }
        for hostname in [
            "8.8.8.8",
            "172.32.0.1",
            "0.0.0.0",
            "127.0.0.1",
            "localhost",
            "office.example.com",
            "192.168.1.20.example.com",
        ] {
            assert!(!is_local_network_hostname(hostname), "{hostname}");
        }
    }
}
