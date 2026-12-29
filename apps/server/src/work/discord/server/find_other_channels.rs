use serde_json::Value;

use super::constants::{FORUM_CHANNEL, TEXT_CHANNEL};
use super::is_office_topic::is_office_topic;
use super::office_mark::OfficeMark;
use super::other_channel::OtherChannel;
use super::read_mark::read_mark;
use super::server_places::ServerPlaces;
use super::take_marks_out::take_marks_out;

/// The text channels and forums `office` left in the server: those with its mark, and those with a topic
/// an office writes that this office doesn't know. The marked ones come last, so a broken try leaves
/// the server marked as that office's.
pub fn find_other_channels(channels: &Value, places: &ServerPlaces, office: &OfficeMark) -> Vec<OtherChannel> {
    let mut others: Vec<OtherChannel> = channels
        .as_array()
        .into_iter()
        .flatten()
        .filter(|channel| channel["type"] == TEXT_CHANNEL || channel["type"] == FORUM_CHANNEL)
        .filter_map(|channel| {
            let id = channel["id"].as_str()?;
            let topic = channel["topic"].as_str().unwrap_or_default();
            let is_marked = topic
                .lines()
                .any(|line| read_mark(line).is_some_and(|mark| mark.id == office.id));
            if is_marked {
                return Some(OtherChannel {
                    id: id.to_owned(),
                    unmarked_topic: Some(take_marks_out(topic)),
                });
            }

            (is_office_topic(topic) && !places.knows(id)).then(|| OtherChannel {
                id: id.to_owned(),
                unmarked_topic: None,
            })
        })
        .collect();
    others.sort_by_key(|channel| channel.unmarked_topic.is_some());

    others
}

#[cfg(test)]
mod tests {
    use indexmap::IndexMap;
    use serde_json::json;

    use super::find_other_channels;
    use crate::work::discord::server::constants::{GENERAL_TOPIC, IDEAS_TOPIC};
    use crate::work::discord::server::office_mark::OfficeMark;
    use crate::work::discord::server::other_channel::OtherChannel;
    use crate::work::discord::server::server_places::ServerPlaces;
    use crate::work::discord::server::write_project_topic::write_project_topic;

    fn office(id: &str) -> OfficeMark {
        OfficeMark {
            name: "Blog office".to_owned(),
            id: id.to_owned(),
        }
    }

    fn moved(id: &str) -> OtherChannel {
        OtherChannel {
            id: id.to_owned(),
            unmarked_topic: None,
        }
    }

    #[test]
    fn finds_the_other_offices_channels_and_its_marked_one_last() {
        let marked = format!("Ours.\n{GENERAL_TOPIC}\nUsed by the office “Blog office” (other-id).");
        let channels = json!([
            { "id": "1", "type": 0, "topic": marked },
            { "id": "2", "type": 0, "topic": write_project_topic("blog") },
            { "id": "3", "type": 15, "topic": IDEAS_TOPIC },
            { "id": "4", "type": 0, "topic": "The owner's own." },
            { "id": "5", "type": 0, "topic": GENERAL_TOPIC },
            { "id": "6", "type": 4, "name": "Blog office", "topic": GENERAL_TOPIC },
            { "id": "7", "type": 0, "topic": "Used by the office “Third” (third-id)." },
            { "id": "8", "type": 0 }
        ]);
        let places = ServerPlaces {
            general_channel: Some("5".to_owned()),
            ..ServerPlaces::default()
        };

        assert_eq!(
            find_other_channels(&channels, &places, &office("other-id")),
            [
                moved("2"),
                moved("3"),
                OtherChannel {
                    id: "1".to_owned(),
                    unmarked_topic: Some(format!("Ours.\n{GENERAL_TOPIC}")),
                },
            ]
        );
    }

    #[test]
    fn moves_a_known_channel_only_when_the_other_office_marked_it() {
        let marked = format!("{GENERAL_TOPIC}\nUsed by the office “Blog office” (other-id).");
        let channels = json!([
            { "id": "1", "type": 0, "topic": marked },
            { "id": "2", "type": 0, "topic": write_project_topic("shop") },
            { "id": "3", "type": 15, "topic": IDEAS_TOPIC }
        ]);
        let places = ServerPlaces {
            general_channel: Some("1".to_owned()),
            project_channels: IndexMap::from([("shop".to_owned(), "2".to_owned())]),
            moved_channels: vec!["3".to_owned()],
            ..ServerPlaces::default()
        };

        let others = find_other_channels(&channels, &places, &office("other-id"));

        assert_eq!(others.len(), 1);
        assert_eq!(others[0].id, "1");
        assert!(
            find_other_channels(&channels, &places, &office("")).is_empty(),
            "an earlier office left no mark"
        );
    }
}
