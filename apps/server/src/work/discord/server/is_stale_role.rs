use serde_json::Value;

use super::find_role_title::find_role_title;

/// Whether the role is the one on record under `id` and still has a name the office gave it for who had
/// it before, while its colleague is called `name` today. The office only ever calls a role by its own
/// title, alone or after a colleague's name. So a name without that title is one the owner gave the
/// role, and stays theirs. The role's rights play no part, since a new name changes none of them. A
/// field Discord leaves out counts as no difference.
pub fn is_stale_role(role: &Value, id: &str, name: &str) -> bool {
    let Some(present) = role["name"].as_str() else {
        return false;
    };
    let title = find_role_title(present);

    role["id"] == id && present != name && title.is_some() && title == find_role_title(name)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::is_stale_role;

    #[test]
    fn finds_the_role_on_record_that_is_named_for_who_had_it_before() {
        let sam = json!({ "id": "2", "name": "Sam (Builder)" });
        let nobody = json!({ "id": "2", "name": "Builder" });
        let with_rights = json!({ "id": "2", "name": "Sam (Builder)", "permissions": "1024" });

        assert!(is_stale_role(&sam, "2", "Nigar (Builder)"));
        assert!(is_stale_role(&sam, "2", "Builder"));
        assert!(is_stale_role(&nobody, "2", "Nigar (Builder)"));
        assert!(
            is_stale_role(&with_rights, "2", "Builder"),
            "a rename changes no rights"
        );
    }

    #[test]
    fn keeps_a_role_named_as_today_and_one_that_isnt_on_record_under_the_id() {
        let nigar = json!({ "id": "2", "name": "Nigar (Builder)" });
        let stray = json!({ "id": "30", "name": "Sam (Builder)" });

        assert!(!is_stale_role(&nigar, "2", "Nigar (Builder)"));
        assert!(!is_stale_role(&stray, "2", "Nigar (Builder)"));
    }

    #[test]
    fn keeps_a_name_the_owner_gave_or_one_discord_leaves_out() {
        for name in [
            "The planner",
            "Blue",
            "Sam the builder",
            "Builders",
            "Reviewer",
            "Sam (Reviewer)",
        ] {
            let renamed = json!({ "id": "2", "name": name });

            assert!(!is_stale_role(&renamed, "2", "Builder"), "{name}");
            assert!(!is_stale_role(&renamed, "2", "Nigar (Builder)"), "{name}");
        }
        assert!(!is_stale_role(&json!({ "id": "2" }), "2", "Builder"));
        assert!(!is_stale_role(&json!({ "name": "Sam (Builder)" }), "2", "Builder"));
    }
}
