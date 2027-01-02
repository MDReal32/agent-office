use std::path::Path;

const PLAYWRIGHT_PACKAGE: &str = "@playwright/mcp";
const OWN_CHOICES: [&str; 5] = [
    "--browser",
    "--executable-path",
    "--cdp-endpoint",
    "--config",
    "--extension",
];

/// What Playwright's server is told to use Microsoft Edge: only where Chrome, which it looks for by
/// itself, isn't installed and Edge is, and the project's config chose nothing.
pub fn choose_browser(args: &[String], os: &str, is_installed: impl Fn(&Path) -> bool) -> Vec<String> {
    let is_playwright = args.iter().any(|arg| arg.starts_with(PLAYWRIGHT_PACKAGE));
    let has_own_choice = args
        .iter()
        .any(|arg| OWN_CHOICES.contains(&arg.split('=').next().unwrap_or(arg)));
    if !is_playwright || has_own_choice {
        return Vec::new();
    }
    let (chrome, edge) = find_browser_paths(os);
    let is_any_installed = |paths: &[&str]| paths.iter().any(|path| is_installed(Path::new(path)));

    if !is_any_installed(chrome) && is_any_installed(edge) {
        vec!["--browser".to_owned(), "msedge".to_owned()]
    } else {
        Vec::new()
    }
}

/// Where Playwright looks for Chrome and for Edge.
fn find_browser_paths(os: &str) -> (&'static [&'static str], &'static [&'static str]) {
    match os {
        "macos" => (
            &["/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"],
            &["/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge"],
        ),
        "windows" => (
            &[
                r"C:\Program Files\Google\Chrome\Application\chrome.exe",
                r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe",
            ],
            &[
                r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
                r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
            ],
        ),
        _ => (&["/opt/google/chrome/chrome"], &["/opt/microsoft/msedge/msedge"]),
    }
}

#[cfg(test)]
mod tests {
    use super::choose_browser;
    use crate::workspace::program_server_config::ProgramServerConfig;

    fn choose(args: &[String], installed: &[&str]) -> Vec<String> {
        choose_browser(args, "macos", |path| installed.iter().any(|name| path.ends_with(name)))
    }

    #[test]
    fn takes_edge_only_where_chrome_is_missing() {
        let args = ProgramServerConfig::playwright().args;

        assert_eq!(choose(&args, &["Microsoft Edge"]), ["--browser", "msedge"]);
        assert!(choose(&args, &["Google Chrome", "Microsoft Edge"]).is_empty());
        assert!(choose(&args, &[]).is_empty());
    }

    #[test]
    fn leaves_a_projects_own_choice_and_own_server_alone() {
        for own in [
            &["-y", "@playwright/mcp@0.0.88", "--browser=firefox"][..],
            &["-y", "@playwright/mcp@0.0.88", "--executable-path", "/opt/browser"],
            &["-y", "another-browser-server"],
        ] {
            let args: Vec<String> = own.iter().map(|&arg| arg.to_owned()).collect();

            assert!(choose(&args, &["Microsoft Edge"]).is_empty(), "{own:?}");
        }
    }
}
