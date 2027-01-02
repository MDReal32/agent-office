use std::path::Path;

use serde_json::{Value, json};

use crate::workspace::constants::HOME_STATE_DIRECTORY;

/// The settings that let the coordinator who talks with the owner read the whole office home, whichever
/// folder they work in, but neither what the office keeps for itself, its tokens among it, nor the
/// environment files.
pub fn build_home_access(home: &Path) -> Value {
    let home = home.display();

    json!({
        "permissions": {
            "additionalDirectories": [home.to_string()],
            "deny": [
                format!("Read(/{home}/{HOME_STATE_DIRECTORY}/**)"),
                format!("Read(/{home}/**/.env)"),
                format!("Read(/{home}/**/.env.*)"),
            ],
        }
    })
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::build_home_access;

    #[test]
    fn opens_the_home_but_not_what_the_office_keeps_for_itself() {
        let permissions = build_home_access(Path::new("/office-home"))["permissions"].clone();

        assert_eq!(permissions["additionalDirectories"][0], "/office-home");
        assert_eq!(
            permissions["deny"],
            serde_json::json!([
                "Read(//office-home/.state/**)",
                "Read(//office-home/**/.env)",
                "Read(//office-home/**/.env.*)",
            ])
        );
    }
}
