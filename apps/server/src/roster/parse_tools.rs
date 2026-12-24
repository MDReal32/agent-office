use super::agent_tools::AgentTools;
use super::split_tool_names::split_tool_names;

/// An agent's tools as a list, from Claude Code's comma-separated string or a YAML list.
pub fn parse_tools(tools: Option<AgentTools>) -> Vec<String> {
    let names: Vec<String> = match tools {
        Some(AgentTools::Listed(listed)) => split_tool_names(&listed).map(str::to_owned).collect(),
        Some(AgentTools::Sequence(names)) => names,
        None => Vec::new(),
    };

    names
        .iter()
        .map(|name| name.trim())
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .collect()
}
