use serde_json::Value;

use super::constants::{MESSAGE_KINDS, POST_KINDS};

/// Whether a channel never had a message or a post: Discord names no last message for it, none of the
/// active `threads` starts in it, and, for a kind that holds messages, the `newest` one it was asked for
/// is none. Forums and media channels hold only posts, which are threads. `newest` is None when it
/// couldn't be read, and a channel of another kind can't be told; both count as having something.
pub fn is_empty_channel(channel: &Value, threads: &[Value], newest: Option<&Value>) -> bool {
    let has_thread = threads.iter().any(|thread| thread["parent_id"] == channel["id"]);
    if !channel["last_message_id"].is_null() || has_thread {
        return false;
    }
    let is_kind = |kinds: &[u64]| kinds.iter().any(|kind| channel["type"] == *kind);
    if is_kind(&POST_KINDS) {
        return true;
    }

    is_kind(&MESSAGE_KINDS) && newest.and_then(Value::as_array).is_some_and(Vec::is_empty)
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::is_empty_channel;

    fn channel(kind: u64) -> Value {
        json!({ "id": "1", "type": kind })
    }

    #[test]
    fn counts_a_channel_without_any_message_as_empty() {
        let nothing = json!([]);
        let elsewhere = [json!({ "id": "9", "parent_id": "2" })];

        for kind in [0, 2, 5, 13] {
            assert!(is_empty_channel(&channel(kind), &[], Some(&nothing)), "{kind}");
        }
        let unnamed = json!({ "id": "1", "type": 0, "last_message_id": null });
        assert!(is_empty_channel(&unnamed, &elsewhere, Some(&nothing)));
        assert!(
            is_empty_channel(&channel(15), &elsewhere, None),
            "a forum needs no read"
        );
        assert!(is_empty_channel(&channel(16), &[], None), "nor does a media channel");
    }

    #[test]
    fn counts_a_last_message_a_newest_one_or_an_active_thread_as_something() {
        let nothing = json!([]);
        let message = json!([{ "id": "5" }]);
        let inside = [json!({ "id": "9", "parent_id": "1" })];
        let with_last = |kind: u64| json!({ "id": "1", "type": kind, "last_message_id": "5" });

        for kind in [0, 2, 15, 16] {
            assert!(!is_empty_channel(&with_last(kind), &[], Some(&nothing)), "{kind}");
            assert!(!is_empty_channel(&channel(kind), &inside, Some(&nothing)), "{kind}");
        }
        assert!(!is_empty_channel(&channel(0), &[], Some(&message)));
    }

    #[test]
    fn counts_what_it_cant_read_as_something() {
        assert!(
            !is_empty_channel(&channel(0), &[], None),
            "its messages couldn't be read"
        );
        assert!(!is_empty_channel(&channel(5), &[], Some(&json!({ "message": "?" }))));
        assert!(
            !is_empty_channel(&channel(14), &[], Some(&json!([]))),
            "an unknown kind"
        );
    }
}
