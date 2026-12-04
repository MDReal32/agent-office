use super::constants::LOOPBACK_HOSTNAMES;

pub fn is_loopback_hostname(hostname: &str) -> bool {
    LOOPBACK_HOSTNAMES.contains(&hostname)
}
