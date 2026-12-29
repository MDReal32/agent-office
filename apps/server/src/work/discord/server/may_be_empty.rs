use serde_json::Value;

use super::constants::HISTORY_LISTS;

/// Whether a channel may never have had a message or a post, as far as the server's list of channels
/// and its active `threads` tell: Discord names no last one for it, none of the threads starts in it,
/// and it is of a kind whose history can be read. Only its lists in `HISTORY_LISTS`, all empty, make it
/// sure. A channel without a last one named counts as having none.
pub fn may_be_empty(channel: &Value, threads: &[Value]) -> bool {
    let has_thread = threads.iter().any(|thread| thread["parent_id"] == channel["id"]);
    let is_readable = HISTORY_LISTS.iter().any(|list| list.is_for(channel));

    channel["last_message_id"].is_null() && !has_thread && is_readable
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::may_be_empty;

    fn channel(kind: u64) -> Value {
        json!({ "id": "1", "type": kind })
    }

    #[test]
    fn lets_a_channel_without_a_last_message_or_an_active_thread_be_read() {
        let elsewhere = [json!({ "id": "9", "parent_id": "2" })];

        for kind in [0, 2, 5, 13, 15, 16] {
            assert!(may_be_empty(&channel(kind), &[]), "{kind}");
            assert!(may_be_empty(&channel(kind), &elsewhere), "{kind}");
        }
        let unnamed = json!({ "id": "1", "type": 0, "last_message_id": null });
        assert!(may_be_empty(&unnamed, &[]));
    }

    #[test]
    fn counts_a_last_message_or_an_active_thread_as_something() {
        let inside = [json!({ "id": "9", "parent_id": "1" })];
        let with_last = |kind: u64| json!({ "id": "1", "type": kind, "last_message_id": "5" });

        for kind in [0, 2, 5, 13, 15, 16] {
            assert!(!may_be_empty(&with_last(kind), &[]), "{kind}");
            assert!(!may_be_empty(&channel(kind), &inside), "{kind}");
        }
    }

    #[test]
    fn counts_a_kind_whose_history_cant_be_read_as_something() {
        assert!(!may_be_empty(&channel(14), &[]), "a directory");
        assert!(!may_be_empty(&json!({ "id": "1" }), &[]), "no kind at all");
    }
}
