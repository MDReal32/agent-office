use std::collections::HashSet;

use super::launch_error::LaunchError;
use super::listen_address::listen_address;
use super::office_listener::OfficeListener;

/// Listens at every one of the office's addresses, once where two are the same.
pub async fn listen_at_urls(urls: impl IntoIterator<Item = &str>) -> Result<OfficeListener, LaunchError> {
    let mut listener = OfficeListener::default();
    let mut listened = HashSet::new();
    for url in urls {
        let address = listen_address(url).unwrap_or_else(|| url.to_owned());
        if !listened.insert(address.clone()) {
            continue;
        }
        let bound = OfficeListener::bind(&address)
            .await
            .map_err(|source| LaunchError::Listen { address, source })?;
        listener.join(bound);
    }

    Ok(listener)
}
