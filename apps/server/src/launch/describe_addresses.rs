use super::find_local_url::find_local_url;
use super::launch_options::LaunchOptions;
use crate::setup::build_callback_url::build_callback_url;

/// Where the office is open, for the person who started it: on this machine and in the local network,
/// or how to open it there. GitHub sends nobody back to an address its app doesn't list, so the ones
/// `--host` adds are named for it too.
pub fn describe_addresses(office_url: &str, network_urls: &[String], options: LaunchOptions) -> String {
    let local_url = find_local_url(office_url);
    let saved = (local_url != office_url).then_some(office_url);
    let mut lines = vec![format!("  ➜  Local:    {local_url}")];
    lines.extend(
        saved
            .into_iter()
            .chain(network_urls.iter().map(String::as_str))
            .map(|url| format!("  ➜  Network:  {url}")),
    );
    if lines.len() == 1 {
        lines.push(if options.on_network {
            "  ➜  Network:  this machine is in no local network".to_owned()
        } else {
            "  ➜  Network:  use --host to open it there too".to_owned()
        });
    }
    if !network_urls.is_empty() {
        lines.push("\n  To sign in there, the GitHub App has to list as a callback URL:".to_owned());
        lines.extend(
            network_urls
                .iter()
                .map(|url| format!("     {}", build_callback_url(url))),
        );
    }

    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::describe_addresses;
    use crate::launch::launch_options::LaunchOptions;

    fn describe(office_url: &str, network_urls: &[&str], on_network: bool) -> String {
        let network_urls: Vec<String> = network_urls.iter().map(|url| (*url).to_owned()).collect();
        let options = LaunchOptions {
            open_browser: false,
            on_network,
        };

        describe_addresses(office_url, &network_urls, options)
    }

    #[test]
    fn names_every_address_or_how_to_get_one_in_the_network() {
        assert_eq!(
            describe("http://localhost:3500", &[], false),
            "  ➜  Local:    http://localhost:3500\n  ➜  Network:  use --host to open it there too"
        );
        assert_eq!(
            describe("http://localhost:3500", &["http://192.168.1.20:3500"], true),
            "  ➜  Local:    http://localhost:3500\n  ➜  Network:  http://192.168.1.20:3500\n\n  To sign in there, the GitHub App has to list as a callback URL:\n     http://192.168.1.20:3500/ooauth2/callback/github"
        );
        assert_eq!(
            describe("http://192.168.1.20:3500", &[], false),
            "  ➜  Local:    http://localhost:3500\n  ➜  Network:  http://192.168.1.20:3500"
        );
        assert!(describe("http://localhost:3500", &[], true).ends_with("in no local network"));
    }
}
