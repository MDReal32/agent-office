use serde_json::Value;

use super::constants::{NO_PERMISSIONS, ROLE_TITLES};
use super::server_places::ServerPlaces;

/// Whether a role looks and is named exactly like one the office makes for a colleague, while the office
/// has no record of it and no colleague is called by its name today, as one left from a colleague who
/// left or from an earlier office would be. Discord doesn't say who made a role, so this is all a clean
/// can go by. A field Discord leaves out counts as a difference, and the role stays.
pub fn is_stray_role(role: &Value, places: &ServerPlaces, names: &[String]) -> bool {
    let (Some(id), Some(name)) = (role["id"].as_str(), role["name"].as_str()) else {
        return false;
    };
    let is_on_record = id == places.server_id || places.roles.values().any(|known| known == id);
    let is_bare = role["permissions"] == NO_PERMISSIONS
        && role["mentionable"] == true
        && role["managed"] == false
        && role["color"] == 0
        && role["hoist"] == false;
    let is_titled = ROLE_TITLES
        .iter()
        .any(|title| name == *title || name.ends_with(&format!(" ({title})")));

    !is_on_record && is_bare && is_titled && !names.iter().any(|today| today == name)
}

#[cfg(test)]
mod tests {
    use indexmap::IndexMap;
    use serde_json::{Value, json};

    use super::is_stray_role;
    use crate::work::discord::server::server_places::ServerPlaces;

    fn places() -> ServerPlaces {
        ServerPlaces {
            server_id: "7".to_owned(),
            roles: IndexMap::from([
                ("coordinator".to_owned(), "1".to_owned()),
                ("builder".to_owned(), "2".to_owned()),
            ]),
            ..ServerPlaces::default()
        }
    }

    fn names() -> Vec<String> {
        ["Aysel (Coordinator)", "Builder", "Reviewer", "QA"]
            .map(str::to_owned)
            .to_vec()
    }

    fn role(id: &str, name: &str) -> Value {
        json!({
            "id": id,
            "name": name,
            "permissions": "0",
            "mentionable": true,
            "managed": false,
            "color": 0,
            "hoist": false
        })
    }

    fn with(mut role: Value, field: &str, value: Value) -> Value {
        role[field] = value;

        role
    }

    #[test]
    fn finds_a_bare_role_named_for_a_colleague_nobody_is_called_today() {
        let places = places();

        assert!(is_stray_role(&role("30", "Sam (Builder)"), &places, &names()));
        assert!(is_stray_role(&role("31", "Coordinator"), &places, &names()));
        assert!(is_stray_role(&role("32", "Kim (QA)"), &places, &names()));
    }

    #[test]
    fn keeps_a_role_on_record_or_one_a_colleague_is_called_by() {
        let places = places();

        assert!(!is_stray_role(&role("2", "Sam (Builder)"), &places, &names()));
        assert!(!is_stray_role(&role("7", "Coordinator"), &places, &names()));
        assert!(!is_stray_role(&role("30", "Builder"), &places, &names()));
        assert!(!is_stray_role(&role("31", "Aysel (Coordinator)"), &places, &names()));
    }

    #[test]
    fn keeps_a_role_named_otherwise() {
        let places = places();

        for name in [
            "Moderators",
            "Builders",
            "Sam (Designer)",
            "Sam(Builder)",
            "Builder (Sam)",
        ] {
            assert!(!is_stray_role(&role("30", name), &places, &names()), "{name}");
        }
    }

    #[test]
    fn keeps_a_role_shaped_otherwise_or_with_a_field_left_out() {
        let places = places();
        let stray = role("30", "Sam (Builder)");
        let shaped_otherwise = [
            with(stray.clone(), "permissions", json!("1024")),
            with(stray.clone(), "mentionable", json!(false)),
            with(stray.clone(), "managed", json!(true)),
            with(stray.clone(), "color", json!(3_447_003)),
            with(stray.clone(), "hoist", json!(true)),
            with(stray.clone(), "id", Value::Null),
        ];

        for role in shaped_otherwise {
            assert!(!is_stray_role(&role, &places, &names()), "{role}");
        }
        for field in ["permissions", "mentionable", "managed", "color", "hoist", "name"] {
            let mut role = stray.clone();
            role.as_object_mut().unwrap().remove(field);

            assert!(!is_stray_role(&role, &places, &names()), "{field}");
        }
    }
}
