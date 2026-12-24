use serde_json::{Map, Value};

use super::constants::{ACTIVITY_FIELDS, PLAN_INPUT_FIELDS, TOOL_INPUT_FIELDS};
use super::pick_fields::pick_fields;
use crate::activity::constants::{PLAN_TOOL, TODOS_TOOL};

/// Trims a hook's input to what the office draws, so a large tool input, such as a file being written,
/// is never sent. A task list tool's steps are kept, so the office can show the list.
pub fn pick_activity(hook_input: &Map<String, Value>) -> Map<String, Value> {
    let mut activity = pick_fields(hook_input, ACTIVITY_FIELDS);
    let Some(Value::Object(tool_input)) = hook_input.get("tool_input") else {
        return activity;
    };
    let is_plan_tool = hook_input
        .get("tool_name")
        .is_some_and(|name| name == PLAN_TOOL || name == TODOS_TOOL);
    let plan_fields: &[&str] = if is_plan_tool { &PLAN_INPUT_FIELDS } else { &[] };
    let tool_input = pick_fields(
        tool_input,
        TOOL_INPUT_FIELDS.into_iter().chain(plan_fields.iter().copied()),
    );
    if !tool_input.is_empty() {
        activity.insert("tool_input".to_owned(), Value::Object(tool_input));
    }

    activity
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::pick_activity;
    use crate::activity::constants::MAX_ACTIVITY_TEXT_LENGTH;

    fn picked(input: &Value) -> Value {
        Value::Object(pick_activity(input.as_object().unwrap()))
    }

    #[test]
    fn keeps_a_tool_name_but_none_of_its_input_such_as_a_file_being_written() {
        let activity = picked(&json!({
            "session_id": "s1",
            "transcript_path": "/home/someone/.claude/projects/repo/s1.jsonl",
            "cwd": "/home/someone/repo",
            "permission_mode": "default",
            "hook_event_name": "PreToolUse",
            "tool_name": "Write",
            "tool_use_id": "toolu_1",
            "tool_input": { "file_path": "/home/someone/repo/.env", "content": "SECRET=1" }
        }));

        assert_eq!(
            activity,
            json!({
                "hook_event_name": "PreToolUse",
                "session_id": "s1",
                "tool_name": "Write",
                "tool_use_id": "toolu_1"
            })
        );
    }

    #[test]
    fn keeps_the_subagent_and_prompt_of_an_agent_call_and_a_subagent_handback() {
        let delegated = picked(&json!({
            "tool_name": "Agent",
            "tool_input": { "subagent_type": "Explore", "prompt": "Find the hooks", "model": "haiku" }
        }));
        let handed_back = picked(&json!({
            "agent_id": "agent-1",
            "tool_name": "SubagentHandback",
            "tool_input": { "message": "Found them" }
        }));

        assert_eq!(
            delegated["tool_input"],
            json!({ "subagent_type": "Explore", "prompt": "Find the hooks" })
        );
        assert_eq!(handed_back["tool_input"], json!({ "message": "Found them" }));
    }

    #[test]
    fn keeps_a_task_list_tool_steps_and_never_the_same_fields_of_another_tool() {
        let items = json!([{ "content": "Stream the replies", "status": "in_progress" }]);
        let plan = picked(&json!({
            "tool_name": "mcp__ccd_turn__update_plan",
            "tool_input": { "items": items, "scope": "continuation" }
        }));
        let other = picked(&json!({ "tool_name": "mcp__some__tool", "tool_input": { "items": ["private"] } }));

        assert_eq!(plan["tool_input"], json!({ "items": items }));
        assert_eq!(other.get("tool_input"), None);
    }

    #[test]
    fn cuts_a_long_closing_text_to_what_the_office_accepts() {
        let activity = picked(&json!({ "last_assistant_message": "a".repeat(MAX_ACTIVITY_TEXT_LENGTH + 10) }));

        assert_eq!(
            activity["last_assistant_message"].as_str().unwrap().len(),
            MAX_ACTIVITY_TEXT_LENGTH
        );
    }
}
