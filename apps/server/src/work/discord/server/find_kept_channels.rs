use serde_json::Value;

use super::constants::COMMUNITY_CHANNELS;
use super::server_places::ServerPlaces;

/// The ids of the channels and categories in the server that a clean leaves as they are: those the
/// office uses or moved out of the way, its archive, the community channels Discord names in its answer
/// about the `server`, and every category that holds one of them.
pub fn find_kept_channels(places: &ServerPlaces, server: &Value, channels: &Value) -> Vec<String> {
    let community: Vec<&str> = COMMUNITY_CHANNELS
        .iter()
        .filter_map(|field| server[*field].as_str())
        .collect();
    let is_used = |id: &str| places.knows(id) || places.archive.as_deref() == Some(id) || community.contains(&id);
    let channels: Vec<&Value> = channels.as_array().into_iter().flatten().collect();
    let used: Vec<&Value> = channels
        .iter()
        .copied()
        .filter(|channel| channel["id"].as_str().is_some_and(is_used))
        .collect();

    channels
        .iter()
        .filter_map(|channel| {
            let id = channel["id"].as_str()?;
            let is_kept = used.iter().any(|used| used["id"] == id || used["parent_id"] == id);

            is_kept.then(|| id.to_owned())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use indexmap::IndexMap;
    use serde_json::json;

    use super::find_kept_channels;
    use crate::work::discord::server::server_places::ServerPlaces;

    #[test]
    fn keeps_what_the_office_uses_and_the_categories_around_it() {
        let places = ServerPlaces {
            server_id: "7".to_owned(),
            general_channel: Some("1".to_owned()),
            project_channels: IndexMap::from([
                ("shop".to_owned(), "2".to_owned()),
                ("blog".to_owned(), "3".to_owned()),
            ]),
            put_away: vec!["blog".to_owned()],
            archive: Some("20".to_owned()),
            ideas_channel: Some("4".to_owned()),
            moved_channels: vec!["5".to_owned()],
            ..ServerPlaces::default()
        };
        let server = json!({
            "id": "7",
            "rules_channel_id": "6",
            "public_updates_channel_id": "8",
            "safety_alerts_channel_id": null
        });
        let channels = json!([
            { "id": "10", "type": 4, "name": "Text Channels" },
            { "id": "1", "type": 0, "parent_id": "10" },
            { "id": "11", "type": 0, "parent_id": "10" },
            { "id": "2", "type": 0 },
            { "id": "20", "type": 4, "name": "archive" },
            { "id": "3", "type": 0, "parent_id": "20" },
            { "id": "12", "type": 0, "parent_id": "20" },
            { "id": "4", "type": 15 },
            { "id": "21", "type": 4, "name": "Blog office" },
            { "id": "5", "type": 0, "parent_id": "21" },
            { "id": "6", "type": 0 },
            { "id": "22", "type": 4, "name": "Community" },
            { "id": "8", "type": 5, "parent_id": "22" },
            { "id": "23", "type": 4, "name": "Voice Channels" },
            { "id": "13", "type": 2, "parent_id": "23" },
            { "id": "14", "type": 0, "name": "tasks" }
        ]);

        assert_eq!(
            find_kept_channels(&places, &server, &channels),
            ["10", "1", "2", "20", "3", "4", "21", "5", "6", "22", "8"]
        );
    }

    #[test]
    fn keeps_nothing_of_a_server_the_office_has_nothing_in() {
        let places = ServerPlaces {
            server_id: "7".to_owned(),
            ..ServerPlaces::default()
        };
        let channels = json!([
            { "id": "10", "type": 4 },
            { "id": "1", "type": 0, "parent_id": "10" }
        ]);

        assert!(find_kept_channels(&places, &json!({ "id": "7" }), &channels).is_empty());
    }
}
