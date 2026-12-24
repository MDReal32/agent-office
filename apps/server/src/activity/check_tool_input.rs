use super::check_activity_text::check_activity_text;
use super::check_agent_type::check_agent_type;
use super::check_plan_steps::check_plan_steps;
use super::tool_input::ToolInput;

/// Refuses a tool input with a text too long to report, a subagent no agent can be, a task list too
/// long, or a step position below 1.
pub fn check_tool_input(input: &ToolInput) -> Result<(), String> {
    for (field, text) in [
        ("tool_input.prompt", &input.prompt),
        ("tool_input.description", &input.description),
        ("tool_input.message", &input.message),
    ] {
        check_activity_text(field, text.as_deref())?;
    }
    if let Some(subagent_type) = input.subagent_type.as_deref().filter(|name| !name.is_empty()) {
        check_agent_type("tool_input.subagent_type", subagent_type)?;
    }
    for (field, steps) in [("tool_input.items", &input.items), ("tool_input.todos", &input.todos)] {
        check_plan_steps(field, steps.as_deref())?;
    }
    if input
        .done
        .iter()
        .flatten()
        .chain(&input.start)
        .any(|position| *position == 0)
    {
        return Err("tool_input: step positions count from 1".to_owned());
    }

    Ok(())
}
