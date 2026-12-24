use std::path::Path;

use serde_json::{Map, Value, json};

use super::constants::{CLAUDE_SETTINGS_FILE, OFFICE_PACKAGE_NAME, OFFICE_VERSION, PLUGIN_ID, PLUGIN_MARKETPLACE};
use super::office_source::OfficeSource;
use super::read_json_object::read_json_object;
use super::setup_error::SetupError;
use super::write_json_object::write_json_object;

const MARKETPLACES_KEY: &str = "extraKnownMarketplaces";

const PLUGINS_KEY: &str = "enabledPlugins";

/// Lists the office's plugin marketplace and enables the plugin in the workspace's Claude Code
/// settings: the npm package at the version setup runs, so every machine that clones the workspace
/// finds it, or the checkout's folder, which only this machine has. A marketplace or plugin the
/// workspace already set is left alone, except an entry for the office's npm package, which follows the
/// office's version. Answers whether it changed them.
pub fn enable_office_plugin(workspace_root: &Path, office_source: &OfficeSource) -> Result<bool, SetupError> {
    let file = workspace_root.join(CLAUDE_SETTINGS_FILE);
    let mut settings = read_json_object(&file)?;
    let before = settings.clone();
    let source = match office_source {
        OfficeSource::Package => {
            json!({ "source": "npm", "package": OFFICE_PACKAGE_NAME, "version": OFFICE_VERSION })
        }
        OfficeSource::Checkout(root) => json!({ "source": "directory", "path": root }),
    };

    let mut section = |key: &str| match settings.entry(key).or_insert_with(|| Value::Object(Map::new())) {
        Value::Object(section) => Ok(std::mem::take(section)),
        _ => Err(SetupError::Read {
            file: file.clone(),
            problem: format!("`{key}` is no JSON object"),
        }),
    };
    let mut marketplaces = section(MARKETPLACES_KEY)?;
    let mut plugins = section(PLUGINS_KEY)?;
    let follows_office = marketplaces.get(PLUGIN_MARKETPLACE).is_none_or(|listed| {
        *office_source == OfficeSource::Package
            && listed["source"]["source"] == "npm"
            && listed["source"]["package"] == OFFICE_PACKAGE_NAME
    });
    if follows_office {
        marketplaces.insert(PLUGIN_MARKETPLACE.to_owned(), json!({ "source": source }));
    }
    plugins.entry(PLUGIN_ID).or_insert(Value::Bool(true));
    settings.insert(MARKETPLACES_KEY.to_owned(), Value::Object(marketplaces));
    settings.insert(PLUGINS_KEY.to_owned(), Value::Object(plugins));
    if settings == before {
        return Ok(false);
    }
    write_json_object(&file, &settings)?;

    Ok(true)
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use serde_json::{Value, json};

    use super::enable_office_plugin;
    use crate::setup::constants::OFFICE_VERSION;
    use crate::setup::office_source::OfficeSource;

    fn checkout() -> OfficeSource {
        OfficeSource::Checkout(PathBuf::from("/opt/agent-office"))
    }

    fn workspace_with(settings: &str) -> tempfile::TempDir {
        let workspace = tempfile::tempdir().unwrap();
        std::fs::create_dir(workspace.path().join(".claude")).unwrap();
        std::fs::write(workspace.path().join(".claude/settings.json"), settings).unwrap();
        workspace
    }

    fn settings_text(workspace: &Path) -> String {
        std::fs::read_to_string(workspace.join(".claude/settings.json")).unwrap()
    }

    fn settings(workspace: &Path) -> Value {
        serde_json::from_str(&settings_text(workspace)).unwrap()
    }

    #[test]
    fn adds_the_marketplace_and_the_plugin_next_to_the_workspace_own_settings_in_their_order() {
        let workspace = workspace_with(
            "{\n\t\"permissions\": {},\n\t\"env\": { \"A\": \"1\" },\n\t\"enabledPlugins\": { \"nx@nx\": true }\n}\n",
        );

        assert!(enable_office_plugin(workspace.path(), &checkout()).unwrap());

        assert_eq!(
            settings(workspace.path()),
            json!({
                "permissions": {},
                "env": { "A": "1" },
                "enabledPlugins": { "nx@nx": true, "agent-office@agent-office": true },
                "extraKnownMarketplaces": {
                    "agent-office": { "source": { "source": "directory", "path": "/opt/agent-office" } }
                }
            })
        );
        assert!(settings_text(workspace.path()).starts_with("{\n\t\"permissions\": {},\n\t\"env\": {"));
    }

    #[test]
    fn leaves_a_marketplace_and_a_plugin_the_workspace_already_set_as_they_are() {
        let text = r#"{"extraKnownMarketplaces": {"agent-office": {"source": {"source": "github", "repo": "example-org/agent-office"}}}, "enabledPlugins": {"agent-office@agent-office": false}}"#;
        let workspace = workspace_with(text);

        assert!(!enable_office_plugin(workspace.path(), &checkout()).unwrap());
        assert!(!enable_office_plugin(workspace.path(), &OfficeSource::Package).unwrap());

        assert_eq!(settings_text(workspace.path()), text);
    }

    #[test]
    fn keeps_the_npm_marketplace_at_the_version_setup_runs() {
        let workspace = workspace_with(
            r#"{"extraKnownMarketplaces": {"agent-office": {"source": {"source": "npm", "package": "@agent-office/cli", "version": "0.0.1-old"}}}}"#,
        );

        assert!(enable_office_plugin(workspace.path(), &OfficeSource::Package).unwrap());
        assert!(!enable_office_plugin(workspace.path(), &OfficeSource::Package).unwrap());

        assert_eq!(
            settings(workspace.path())["extraKnownMarketplaces"]["agent-office"]["source"]["version"],
            OFFICE_VERSION
        );
    }

    #[test]
    fn refuses_settings_that_are_no_json_without_touching_them() {
        let workspace = workspace_with("{ // ours\n}");

        let error = enable_office_plugin(workspace.path(), &checkout()).unwrap_err();

        assert!(error.to_string().contains("settings.json"), "{error}");
        assert_eq!(settings_text(workspace.path()), "{ // ours\n}");
    }
}
