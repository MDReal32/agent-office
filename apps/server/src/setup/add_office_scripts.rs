use serde_json::{Map, Value};

use super::constants::OFFICE_SCRIPTS;

/// Adds the office's scripts to a `package.json`, leaving a script of the same name the workspace
/// already has as it is. Answers the names it added.
pub fn add_office_scripts(manifest: &mut Map<String, Value>) -> Vec<&'static str> {
    let scripts = manifest.entry("scripts").or_insert_with(|| Value::Object(Map::new()));
    let Some(scripts) = scripts.as_object_mut() else {
        return Vec::new();
    };

    OFFICE_SCRIPTS
        .into_iter()
        .filter(|(name, command)| {
            let is_missing = !scripts.contains_key(*name);
            if is_missing {
                scripts.insert((*name).to_owned(), Value::String((*command).to_owned()));
            }
            is_missing
        })
        .map(|(name, _)| name)
        .collect()
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::add_office_scripts;

    #[test]
    fn adds_the_scripts_and_keeps_the_workspace_own_of_the_same_name() {
        let mut manifest = json!({ "name": "app", "scripts": { "build": "vite build", "agent-office": "custom" } })
            .as_object()
            .unwrap()
            .clone();

        assert_eq!(
            add_office_scripts(&mut manifest),
            ["agent-office:stop", "agent-office:setup"]
        );
        assert_eq!(
            Value::Object(manifest),
            json!({
                "name": "app",
                "scripts": {
                    "build": "vite build",
                    "agent-office": "custom",
                    "agent-office:stop": "agent-office stop",
                    "agent-office:setup": "agent-office setup"
                }
            })
        );
    }
}
