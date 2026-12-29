use serde_json::Value;

/// One of the lists Discord keeps of what a channel ever held, for the kinds of channels that have it.
/// The answer to `path`, after the channel's own, holds the list at the JSON pointer `list`.
#[derive(Debug, Clone, Copy)]
pub struct HistoryList {
    pub kinds: &'static [u64],
    pub path: &'static str,
    pub list: &'static str,
}

impl HistoryList {
    pub fn is_for(&self, channel: &Value) -> bool {
        self.kinds.iter().any(|kind| channel["type"] == *kind)
    }

    /// Whether Discord's answer holds the list, and it is empty. An answer that couldn't be read, or one
    /// of another shape, holds something.
    pub fn holds_nothing(&self, answer: Option<&Value>) -> bool {
        answer
            .and_then(|answer| answer.pointer(self.list))
            .and_then(Value::as_array)
            .is_some_and(Vec::is_empty)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::work::discord::server::constants::HISTORY_LISTS;

    fn paths_for(kind: u64) -> Vec<&'static str> {
        let channel = json!({ "id": "1", "type": kind });

        HISTORY_LISTS
            .iter()
            .filter(|list| list.is_for(&channel))
            .map(|list| list.path)
            .collect()
    }

    #[test]
    fn reads_each_kinds_messages_and_threads_put_away() {
        let messages = "messages?limit=1";
        let public = "threads/archived/public?limit=1";
        let private = "threads/archived/private?limit=1";

        assert_eq!(paths_for(0), [messages, public, private], "a text channel");
        assert_eq!(paths_for(5), [messages, public], "an announcement channel");
        for kind in [2, 13] {
            assert_eq!(paths_for(kind), [messages], "{kind}");
        }
        for kind in [15, 16] {
            assert_eq!(paths_for(kind), [public], "{kind}");
        }
        for kind in [4, 14] {
            assert!(paths_for(kind).is_empty(), "{kind}");
        }
    }

    #[test]
    fn holds_nothing_only_when_the_answer_has_an_empty_list() {
        let [messages, public, _] = HISTORY_LISTS;

        assert!(messages.holds_nothing(Some(&json!([]))));
        assert!(public.holds_nothing(Some(&json!({ "threads": [], "members": [], "has_more": false }))));

        assert!(!messages.holds_nothing(Some(&json!([{ "id": "5" }]))));
        assert!(!public.holds_nothing(Some(&json!({ "threads": [{ "id": "9" }], "has_more": false }))));
    }

    #[test]
    fn counts_what_it_cant_read_as_something() {
        let [messages, public, _] = HISTORY_LISTS;

        assert!(!messages.holds_nothing(None), "the messages couldn't be read");
        assert!(!public.holds_nothing(None), "the threads couldn't be read");
        assert!(!messages.holds_nothing(Some(&json!({ "message": "?" }))));
        assert!(!public.holds_nothing(Some(&json!([]))), "no list of threads");
        assert!(!public.holds_nothing(Some(&json!({ "threads": null }))));
    }
}
