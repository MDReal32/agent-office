/// This machine's platform as Claude Code's releases name it, such as `darwin-arm64`, or `None` for one
/// Claude Code isn't built for.
pub fn claude_code_platform(os: &str, arch: &str, is_musl: bool) -> Option<String> {
    let system = match os {
        "macos" => "darwin",
        "linux" => "linux",
        "windows" => "win32",
        _ => return None,
    };
    let processor = match arch {
        "aarch64" => "arm64",
        "x86_64" => "x64",
        _ => return None,
    };
    let libc = if system == "linux" && is_musl { "-musl" } else { "" };

    Some(format!("{system}-{processor}{libc}"))
}

#[cfg(test)]
mod tests {
    use super::claude_code_platform;

    #[test]
    fn names_each_platform_as_the_release_manifest_does() {
        assert_eq!(
            claude_code_platform("macos", "aarch64", false).as_deref(),
            Some("darwin-arm64")
        );
        assert_eq!(
            claude_code_platform("windows", "x86_64", false).as_deref(),
            Some("win32-x64")
        );
        assert_eq!(
            claude_code_platform("linux", "x86_64", true).as_deref(),
            Some("linux-x64-musl")
        );
        assert_eq!(claude_code_platform("freebsd", "x86_64", false), None);
    }
}
