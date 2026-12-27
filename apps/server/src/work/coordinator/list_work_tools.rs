use serde_json::json;

use super::constants::{
    ADD_TASK, ASK_COORDINATOR, CHANGE_WORK, DECIDE_IDEA, GET_STATUS, LIST_IDEAS, PROPOSE_IDEA, REMEMBER_RULE,
    SETTLE_QUESTION,
};
use crate::mcp::mcp_tool::McpTool;
use crate::work::ideas::describe_idea_input::describe_idea_input;

/// The coordinator's tools. Only the master coordinator of an office home has `repositories` whose
/// coordinators it can ask.
pub fn list_work_tools(projects: &[&String], repositories: &[&String]) -> Vec<McpTool> {
    let project = json!({
        "type": "string",
        "enum": projects,
        "description": "The project it is for. Leave it out only when you can't tell."
    });
    let mut idea = describe_idea_input();
    idea["project"].clone_from(&project);
    let tool = |name: &str, description: &str, input_schema| McpTool {
        name: name.to_owned(),
        description: description.to_owned(),
        input_schema,
    };

    let mut tools = vec![
        tool(
            ADD_TASK,
            "Queues something to build, change or fix, which the office then does by itself up to a release. Only for the owner.",
            json!({
                "type": "object",
                "properties": {
                    "project": project,
                    "text": { "type": "string", "description": "What the owner wants, in their own words, whole." }
                },
                "required": ["text"],
                "additionalProperties": false
            }),
        ),
        tool(
            GET_STATUS,
            "Tells what runs, waits and is stuck in every project, what the agents ask each other, and how much of the plan's limits is used.",
            json!({ "type": "object", "properties": {}, "additionalProperties": false }),
        ),
        tool(
            CHANGE_WORK,
            "Pauses or resumes the whole office, one project or one feature, cancels a feature, puts a feature before or after its project's others, or a project before the others. Only when the owner asks for it, and never because of the plan's limits, which the office heeds by itself.",
            json!({
                "type": "object",
                "properties": {
                    "change": { "type": "string", "enum": ["pause", "resume", "cancel", "first", "usual", "last"] },
                    "id": { "type": "integer", "description": "The feature's number, when the change is for one feature." },
                    "project": {
                        "type": "string",
                        "enum": projects,
                        "description": "The project, when the change is for all of it. Without a number and a project, a pause or resume is for the whole office."
                    }
                },
                "required": ["change"],
                "additionalProperties": false
            }),
        ),
        tool(
            REMEMBER_RULE,
            "Writes a rule into a project's brain, which every later plan, build and review heeds. Only for the owner.",
            json!({
                "type": "object",
                "properties": {
                    "project": project,
                    "text": { "type": "string", "description": "The rule, in one or two sentences." }
                },
                "required": ["text"],
                "additionalProperties": false
            }),
        ),
        tool(
            SETTLE_QUESTION,
            "Answers a question the agents couldn't settle, so that they go on with it. Only for the owner.",
            json!({
                "type": "object",
                "properties": {
                    "id": { "type": "integer", "description": "The question's number, as get_status lists it." },
                    "text": { "type": "string", "description": "What the owner decided, in their own words." }
                },
                "required": ["id", "text"],
                "additionalProperties": false
            }),
        ),
        tool(
            PROPOSE_IDEA,
            "Posts an idea in the ideas channel, where the owner decides on it. Only for the owner.",
            json!({
                "type": "object",
                "properties": idea,
                "required": ["title", "text"],
                "additionalProperties": false
            }),
        ),
        tool(
            LIST_IDEAS,
            "Lists the ideas the office had, the newest first, with what became of each and why.",
            json!({ "type": "object", "properties": {}, "additionalProperties": false }),
        ),
        tool(
            DECIDE_IDEA,
            "Notes what the owner decided about an open idea. Only for the owner.",
            json!({
                "type": "object",
                "properties": {
                    "id": { "type": "integer", "description": "The idea's number, as list_ideas gives it." },
                    "verdict": { "type": "string", "enum": ["approve", "reject"] },
                    "reason": { "type": "string", "description": "Why they don't want it, in their own words." }
                },
                "required": ["id", "verdict"],
                "additionalProperties": false
            }),
        ),
    ];
    if !repositories.is_empty() {
        tools.push(tool(
            ASK_COORDINATOR,
            "Asks the coordinator of one repository something about it, and waits for the answer. It reads its repository for that and changes nothing.",
            json!({
                "type": "object",
                "properties": {
                    "repository": { "type": "string", "enum": repositories },
                    "text": { "type": "string", "description": "The question, with all it needs to know to answer it." }
                },
                "required": ["repository", "text"],
                "additionalProperties": false
            }),
        ));
    }

    tools
}
