use super::constants::HOME_CONFIG_HEADER;
use crate::workspace::constants::{HOME_KEY, REPOSITORIES_DIRECTORY};

const PLAIN_PUNCTUATION: [char; 3] = ['-', '_', '.'];

/// An office home's `office.yml`: what the repository's own said, untouched, below the key that makes
/// it a home's. Without a repository the home's agents work in the home itself.
pub fn build_home_config(repository_name: Option<&str>, config: &str) -> String {
    let mark = repository_name.map_or_else(
        || format!("{HOME_KEY}: {{}}\n"),
        |name| format!("{HOME_KEY}:\n  main: {}\n", write_path(name)),
    );
    let start = find_document_start(config);

    format!(
        "{}{HOME_CONFIG_HEADER}{mark}\n{}",
        &config[..start],
        config[start..].trim_start_matches('\n')
    )
}

fn write_path(name: &str) -> String {
    let path = format!("{REPOSITORIES_DIRECTORY}/{name}");
    let is_plain = name
        .chars()
        .all(|character| character.is_alphanumeric() || PLAIN_PUNCTUATION.contains(&character));

    if is_plain {
        path
    } else {
        serde_json::Value::String(path).to_string()
    }
}

/// Where the file's settings start: after the line of dashes some files begin with.
fn find_document_start(config: &str) -> usize {
    let mut end = 0;
    for line in config.split_inclusive('\n') {
        end += line.len();
        let line = line.trim_start_matches('\u{feff}').trim_end();
        if line == "---" {
            return end;
        }
        if !line.is_empty() && !line.starts_with(['#', '%']) {
            break;
        }
    }

    0
}

#[cfg(test)]
mod tests {
    use super::build_home_config;
    use crate::setup::constants::STARTING_OFFICE_CONFIG;
    use crate::workspace::is_office_home::is_office_home;
    use crate::workspace::load_office_config::load_office_config;

    #[test]
    fn keeps_the_repositorys_settings_and_comments_below_the_homes_key() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("office.yml");
        for before in ["", "# Ours\n---\n", "\u{feff}"] {
            std::fs::write(&file, format!("{before}{STARTING_OFFICE_CONFIG}")).unwrap();
            let mut expected = load_office_config(&file).unwrap();
            for name in ["shop", "my shop: \"new\" #1", "-x", "1.0"] {
                let config = build_home_config(Some(name), &format!("{before}{STARTING_OFFICE_CONFIG}"));
                std::fs::write(&file, &config).unwrap();

                let mut read = load_office_config(&file).unwrap();
                let main = read.multirepo.take().unwrap().main;

                assert_eq!(main, Some(format!("repos/{name}")), "{config}");
                expected.multirepo = None;
                assert_eq!(read, expected);
                assert!(config.contains("# How this workspace describes itself"));
                assert!(is_office_home(folder.path()));
            }
        }
    }

    #[test]
    fn makes_a_home_without_a_repository() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("office.yml");
        std::fs::write(&file, build_home_config(None, STARTING_OFFICE_CONFIG)).unwrap();

        assert_eq!(load_office_config(&file).unwrap().multirepo.unwrap().main, None);
    }
}
