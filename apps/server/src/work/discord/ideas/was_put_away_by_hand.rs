use jiff::Timestamp;
use serde_json::Value;

use super::constants::REST_MARGIN;
use crate::work::discord::snowflake_time::snowflake_time;
use crate::work::discord::threads::constants::THREAD_REST;

/// Whether somebody closed the post, since Discord itself only does that after a long silence.
pub fn was_put_away_by_hand(post: &Value) -> bool {
    let newest = post["last_message_id"].as_str().or(post["id"].as_str());
    let spoken_at = newest.and_then(|id| id.parse().ok()).map(snowflake_time);
    let archived_at = post["thread_metadata"]["archive_timestamp"]
        .as_str()
        .and_then(|time| time.parse::<Timestamp>().ok());
    let (Some(spoken_at), Some(archived_at)) = (spoken_at, archived_at) else {
        return false;
    };
    let rest = i64::try_from(THREAD_REST * 60).unwrap_or(i64::MAX);

    archived_at.as_second() - spoken_at < rest - REST_MARGIN
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::was_put_away_by_hand;
    use crate::work::discord::snowflake_at::snowflake_at;

    #[test]
    fn tells_the_owners_closing_from_discords() {
        let spoken_at = 1_798_243_200;
        let post = |archived_at: &str| {
            json!({
                "id": "1",
                "last_message_id": snowflake_at(spoken_at).to_string(),
                "thread_metadata": { "archived": true, "archive_timestamp": archived_at }
            })
        };

        assert!(was_put_away_by_hand(&post("2026-12-28T00:00:00.000000+00:00")));
        assert!(!was_put_away_by_hand(&post("2027-01-02T00:00:05.000000+00:00")));
    }
}
