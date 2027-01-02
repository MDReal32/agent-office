use std::collections::HashSet;

use serde_json::Value;

use super::characters_of_content::characters_of_content;
use super::constants::{COUNTED_CALLS, READ_TOOL};
use super::conversation_entry::conversation_entry;
use super::reading_count::ReadingCount;
use crate::hook::is_person_prompt::is_person_prompt;
use crate::session::writers::constants::{FILE_PATH_INPUT, NOTEBOOK_TOOL, WRITER_FILE_TOOLS};

/// What a run took in before its first Edit, Write, MultiEdit or NotebookEdit, from the lines of its
/// transcript: the distinct files it read, its calls of Read, Grep, Glob and Bash, and the characters of
/// its first prompt and of every tool's result. A subagent's own entries are left out.
pub fn count_reading<'a>(lines: impl IntoIterator<Item = &'a str>) -> ReadingCount {
    let mut files = HashSet::new();
    let mut count = ReadingCount::default();
    let mut has_prompt = false;
    for entry in lines.into_iter().filter_map(conversation_entry) {
        if !has_prompt && is_person_prompt(&entry) {
            has_prompt = true;
            count.characters += characters_of_content(&entry["message"]["content"]);
            continue;
        }
        for block in entry["message"]["content"].as_array().into_iter().flatten() {
            if block["type"] == "tool_result" {
                count.characters += characters_of_content(&block["content"]);
                continue;
            }
            let Some(tool) = tool_of(block) else {
                continue;
            };
            if WRITER_FILE_TOOLS.contains(&tool) || tool == NOTEBOOK_TOOL {
                return ReadingCount {
                    files: files.len(),
                    changed: true,
                    ..count
                };
            }
            if COUNTED_CALLS.contains(&tool) {
                count.calls += 1;
            }
            if tool == READ_TOOL
                && let Some(file) = block["input"][FILE_PATH_INPUT].as_str()
            {
                files.insert(file.to_owned());
            }
        }
    }

    ReadingCount {
        files: files.len(),
        ..count
    }
}

fn tool_of(block: &Value) -> Option<&str> {
    if block["type"] != "tool_use" {
        return None;
    }

    block["name"].as_str()
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::count_reading;
    use crate::reading::reading_count::ReadingCount;

    fn prompt(text: &str) -> Value {
        json!({ "type": "user", "message": { "role": "user", "content": text }, "timestamp": "2026-12-20T09:00:00.000Z" })
    }

    fn calls(tools: &[(&str, Value)]) -> Value {
        let blocks: Vec<Value> = tools
            .iter()
            .map(|(name, input)| json!({ "type": "tool_use", "id": "toolu_1", "name": name, "input": input }))
            .collect();

        json!({ "type": "assistant", "message": { "role": "assistant", "content": blocks } })
    }

    fn results(contents: &[Value]) -> Value {
        let blocks: Vec<Value> = contents
            .iter()
            .map(|content| json!({ "type": "tool_result", "tool_use_id": "toolu_1", "content": content }))
            .collect();

        json!({ "type": "user", "message": { "role": "user", "content": blocks } })
    }

    fn read(file: &str) -> (&'static str, Value) {
        ("Read", json!({ "file_path": file }))
    }

    fn count(entries: &[Value]) -> ReadingCount {
        let lines: Vec<String> = entries.iter().map(Value::to_string).collect();

        count_reading(lines.iter().map(String::as_str))
    }

    #[test]
    fn counts_distinct_files_calls_and_characters_up_to_the_first_change_and_nothing_after_it() {
        let reading = count(&[
            json!({ "type": "user", "isMeta": true, "message": { "content": "<local-command-caveat>Left out.</local-command-caveat>" } }),
            prompt("Your task: Show the list"),
            json!({ "type": "assistant", "message": { "content": [{ "type": "text", "text": "I look first." }, { "type": "tool_use", "name": "Read", "input": { "file_path": "/shop/a.rs" } }] } }),
            results(&[json!("abc")]),
            calls(&[read("/shop/a.rs"), ("Grep", json!({ "pattern": "list" }))]),
            results(&[
                json!([{ "type": "text", "text": "de" }, { "type": "image", "source": {} }]),
                json!("fgh"),
            ]),
            calls(&[
                ("Glob", json!({})),
                ("Bash", json!({ "command": "ls" })),
                ("mcp__thread__read_brief", json!({})),
            ]),
            results(&[json!("ij"), json!("k"), json!("lmn")]),
            json!({ "type": "assistant", "isSidechain": true, "message": { "content": [{ "type": "tool_use", "name": "Read", "input": { "file_path": "/shop/z.rs" } }] } }),
            calls(&[read("/shop/b.rs")]),
            results(&[json!("op")]),
            prompt("Save now."),
            calls(&[("Edit", json!({ "file_path": "/shop/a.rs" })), read("/shop/c.rs")]),
            results(&[json!("The file was updated.")]),
            calls(&[read("/shop/d.rs"), ("Bash", json!({ "command": "ls" }))]),
        ]);

        assert_eq!(
            reading,
            ReadingCount {
                files: 2,
                calls: 6,
                characters: 24 + 3 + 2 + 3 + 2 + 1 + 3 + 2,
                changed: true,
            }
        );
    }

    #[test]
    fn stops_at_each_tool_that_changes_a_file() {
        for tool in ["Edit", "Write", "MultiEdit", "NotebookEdit"] {
            let reading = count(&[
                prompt("Go."),
                calls(&[(tool, json!({})), read("/shop/a.rs")]),
                results(&[json!("abc")]),
            ]);

            assert_eq!(
                reading,
                ReadingCount {
                    files: 0,
                    calls: 0,
                    characters: 3,
                    changed: true,
                },
                "{tool}"
            );
        }
    }

    #[test]
    fn counts_all_of_a_run_that_changed_nothing() {
        let lines = [
            prompt("Go.").to_string(),
            calls(&[read("/shop/a.rs")]).to_string(),
            results(&[json!("abc")]).to_string(),
            r#"{"type":"assistant","mess"#.to_owned(),
        ];

        assert_eq!(
            count_reading(lines.iter().map(String::as_str)),
            ReadingCount {
                files: 1,
                calls: 1,
                characters: 6,
                changed: false,
            }
        );
    }

    #[test]
    fn counts_nothing_of_an_empty_transcript() {
        assert_eq!(count_reading([]), ReadingCount::default());
    }
}
