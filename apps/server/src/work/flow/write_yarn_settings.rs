use std::io;
use std::path::Path;

const YARN_SETTINGS_FILE: &str = ".yarnrc.yml";

const YARN_SETTINGS: &str = "\
httpProxy: \"${HTTP_PROXY:-}\"
httpsProxy: \"${HTTPS_PROXY:-}\"
";

/// Has Yarn go through the sandbox's proxy, the only way out an agent's commands have. Yarn 2 and later
/// don't read the variables that name it, whose address is new in each session, but they do read the
/// settings of the folders above a project, where the project's own go first.
pub fn write_yarn_settings(folder: &Path) -> io::Result<()> {
    let file = folder.join(YARN_SETTINGS_FILE);
    if std::fs::read_to_string(&file).is_ok_and(|settings| settings == YARN_SETTINGS) {
        return Ok(());
    }

    std::fs::write(file, YARN_SETTINGS)
}

#[cfg(test)]
mod tests {
    use super::write_yarn_settings;

    #[test]
    fn names_the_proxy_by_its_variables_and_puts_right_what_was_changed() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join(".yarnrc.yml");
        std::fs::write(&file, "httpProxy: http://old.example.org").unwrap();

        write_yarn_settings(folder.path()).unwrap();
        write_yarn_settings(folder.path()).unwrap();

        assert_eq!(
            std::fs::read_to_string(&file).unwrap(),
            "httpProxy: \"${HTTP_PROXY:-}\"\nhttpsProxy: \"${HTTPS_PROXY:-}\"\n"
        );
    }
}
