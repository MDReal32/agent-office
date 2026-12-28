use super::build_network_urls::build_network_urls;
use super::launch_error::LaunchError;
use super::launch_options::LaunchOptions;

/// The addresses the office answers at besides `office_url`: none unless it is opened to the network. A
/// point-to-point interface is a VPN's, whose other end is somebody else's network, so it stays closed.
pub fn find_network_urls(office_url: &str, options: LaunchOptions) -> Result<Vec<String>, LaunchError> {
    if !options.on_network {
        return Ok(Vec::new());
    }
    let interfaces = if_addrs::get_if_addrs().map_err(LaunchError::Network)?;

    Ok(build_network_urls(
        office_url,
        interfaces
            .iter()
            .filter(|interface| !interface.is_p2p())
            .map(if_addrs::Interface::ip),
    ))
}
