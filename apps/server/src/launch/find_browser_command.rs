use super::system_command::SystemCommand;

/// How each system opens an address in its default browser. Windows' `start` takes its first quoted
/// argument as a window title, hence the empty one.
pub fn find_browser_command(platform: &str, url: &str) -> SystemCommand {
    match platform {
        "macos" => SystemCommand {
            command: "open",
            args: vec![url.to_owned()],
        },
        "windows" => SystemCommand {
            command: "cmd",
            args: vec!["/c".to_owned(), "start".to_owned(), "\"\"".to_owned(), url.to_owned()],
        },
        _ => SystemCommand {
            command: "xdg-open",
            args: vec![url.to_owned()],
        },
    }
}

#[cfg(test)]
mod tests {
    use super::find_browser_command;

    const URL: &str = "http://localhost:3500";

    #[test]
    fn opens_the_address_with_each_system_own_opener() {
        assert_eq!(find_browser_command("macos", URL).command, "open");
        assert_eq!(find_browser_command("macos", URL).args, [URL]);
        assert_eq!(find_browser_command("windows", URL).args, ["/c", "start", "\"\"", URL]);
        assert_eq!(find_browser_command("linux", URL).command, "xdg-open");
    }
}
