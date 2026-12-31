use std::path::Path;

use serde_json::Value;

use super::constants::{PURPOSE, SHOWN_ARGUMENTS};
use super::describe_argument::describe_argument;
use super::leave_out_private::leave_out_private;
use super::shorten_paths::shorten_paths;

/// What any tool is called with: what it is for, then each argument on a line of its own, without its
/// name when it is the only one. Paths are told from `root`, where the agent works. None for a call
/// without arguments.
pub fn describe_tool_call(input: &Value, root: Option<&Path>) -> Option<String> {
    let input = leave_out_private(input);
    let arguments = input.as_object()?;
    let purpose = arguments.get(PURPOSE).and_then(describe_argument);
    let others: Vec<(&String, String)> = arguments
        .iter()
        .filter(|(name, _)| *name != PURPOSE)
        .filter_map(|(name, value)| Some((name, describe_argument(value)?)))
        .collect();
    let is_only_one = others.len() == 1;
    let others =
        others.into_iter().take(SHOWN_ARGUMENTS).map(
            |(name, value)| {
                if is_only_one { value } else { format!("{name}: {value}") }
            },
        );
    let lines: Vec<String> = purpose.into_iter().chain(others).collect();

    (!lines.is_empty()).then(|| shorten_paths(&lines.join("\n"), root))
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use serde_json::{Value, json};

    use super::describe_tool_call;

    fn describe(input: &Value) -> Option<String> {
        describe_tool_call(input, Some(Path::new("/work/shop")))
    }

    #[test]
    fn tells_what_any_tool_is_called_with() {
        for (input, expected) in [
            (
                json!({ "command": "cd /work/shop/apps && cargo test\n  --lib", "description": "Run the tests" }),
                "Run the tests\ncd apps && cargo test --lib",
            ),
            (json!({ "file_path": "/work/shop/src/main.rs" }), "src/main.rs"),
            (
                json!({ "url": "http://localhost:3601/cart" }),
                "http://localhost:3601/cart",
            ),
            (
                json!({ "pattern": "cart", "path": "/work/shop", "-i": true, "multiline": false, "glob": "" }),
                "pattern: cart\npath: .\n-i: true",
            ),
            (
                json!({ "file_path": "/work/shop/a.txt", "content": "one\ntwo\n" }),
                "file_path: a.txt\ncontent: 2 lines",
            ),
            (
                json!({ "edits": [{ "old_string": "SALT=a", "new_string": "SALT=b\nPEPPER=c" }] }),
                "[{\"old_string\":\"1 line\",\"new_string\":\"2 lines\"}]",
            ),
            (
                json!({ "anything": { "new": [1, 2] }, "count": 3 }),
                "anything: {\"new\":[1,2]}\ncount: 3",
            ),
        ] {
            assert_eq!(describe(&input).as_deref(), Some(expected));
        }
    }

    #[test]
    fn says_nothing_of_a_call_without_arguments() {
        assert_eq!(describe(&json!({})), None);
        assert_eq!(describe(&Value::Null), None);
    }

    #[test]
    fn hides_every_secret() {
        for input in [
            json!({ "text": "hunter2", "element": "Password field", "target": "f1" }),
            json!({ "text": "hunter2", "target": "f1" }),
            json!({ "command": "curl -u bob:hunter2 https://example.org", "description": "Signs in with token=hunter2" }),
            json!({ "fields": [{ "name": "Your password", "value": "hunter2" }] }),
            json!({ "apiToken": "hunter2", "url": "https://example.org" }),
            json!({ "command": "curl -H 'Authorization: Bearer hunter2' https://bob:hunter2@example.org" }),
            json!({ "command": "PASSWORD=hunter2 run --token hunter2 --secret=\"hunter2\"" }),
            json!({ "function": "() => localStorage.setItem(\"session\", \"{\\\"accessToken\\\":\\\"hunter2\\\"}\")" }),
        ] {
            let told = describe(&input).unwrap();

            assert!(!told.contains("hunter2") && told.contains("[hidden]"), "{told}");
        }
    }
}
