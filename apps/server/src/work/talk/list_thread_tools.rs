use serde_json::{Value, json};

use super::constants::{ASK, DECIDE, READ_BRIEF, READ_HANDOFFS, READ_THREAD, SAY, SHARE_IDEA};
use super::speaker::Speaker;
use crate::mcp::mcp_tool::McpTool;
use crate::work::ideas::describe_idea_input::describe_idea_input;
use crate::work::office_log::describe_log_tool::describe_log_tool;

pub fn list_thread_tools(reader: Speaker) -> Vec<McpTool> {
    let colleagues: Vec<Speaker> = Speaker::COLLEAGUES
        .into_iter()
        .filter(|speaker| *speaker != reader)
        .collect();
    let tool = |name: &str, description: &str, input_schema| McpTool {
        name: name.to_owned(),
        description: description.to_owned(),
        input_schema,
    };
    let word = |text: &str, to: &str| {
        json!({
            "type": "object",
            "properties": {
                "text": { "type": "string", "description": text },
                "to": { "type": "string", "enum": colleagues, "description": to }
            },
            "required": ["text"],
            "additionalProperties": false
        })
    };
    let nothing: Value = json!({ "type": "object", "properties": {}, "additionalProperties": false });

    vec![
        tool(
            READ_BRIEF,
            "Reads the brief you began with again, word for word. You need it only after your conversation was summed up.",
            nothing.clone(),
        ),
        tool(
            READ_THREAD,
            "Reads what your colleagues and the owner wrote in this feature's thread since you last looked. What was there before you began is in your brief.",
            json!({
                "type": "object",
                "properties": {
                    "older": {
                        "type": "boolean",
                        "description": "Whether to read the last messages in full again, also those your brief left out. It is long, so only when you need one of them."
                    }
                },
                "additionalProperties": false
            }),
        ),
        tool(
            READ_HANDOFFS,
            "Reads what every earlier run of yours on this task wrote itself, also those that are summed up. You need it only when a summary leaves something out.",
            nothing,
        ),
        tool(
            SAY,
            "Says something in the thread, when it adds something the others need.",
            word(
                "What you say, short and plain.",
                "The colleague who should answer. Leave it out when nobody has to.",
            ),
        ),
        tool(
            ASK,
            "Asks the colleagues something you can't settle well alone, and doesn't wait: the answer comes into the thread. You can have one question open.",
            word(
                "The question with what they need to answer it, and what you would do yourself.",
                "The colleague who most likely knows. Leave it out when you can't tell.",
            ),
        ),
        tool(
            DECIDE,
            "Closes your open question with your decision and why, and writes it into the project brain.",
            json!({
                "type": "object",
                "properties": {
                    "decision": { "type": "string", "description": "What holds now, in one sentence." },
                    "reason": { "type": "string", "description": "Why, in one sentence." }
                },
                "required": ["decision", "reason"],
                "additionalProperties": false
            }),
        ),
        tool(
            SHARE_IDEA,
            "Puts an idea for the project before the owner, who decides whether it is ever built. It has nothing to do with your task, which you go on with.",
            json!({
                "type": "object",
                "properties": describe_idea_input(),
                "required": ["title", "text"],
                "additionalProperties": false
            }),
        ),
        describe_log_tool(),
    ]
}
