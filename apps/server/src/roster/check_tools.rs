use super::agent_tools::AgentTools;
use super::constants::{AGENT_NAME_MAX_LENGTH, AGENT_TOOLS_MAX, TOOLS_SEPARATOR};
use super::parse_tools::parse_tools;
use crate::validation::is_blank::is_blank;
use crate::validation::require_at_most::require_at_most;

/// Why an agent can't have these tools. Its file holds them as one string, so they are refused unless
/// that string reads back as the same tools: one split in two would give the agent other permissions.
/// The string checked ends in a separator, so a bracket left open in the last tool shows too.
pub fn check_tools(tools: &[String]) -> Result<(), String> {
    if tools.len() > AGENT_TOOLS_MAX {
        return Err(format!("tools: must be at most {AGENT_TOOLS_MAX}"));
    }
    for tool in tools {
        if is_blank(tool) {
            return Err("tools: a tool must be named".to_owned());
        }
        require_at_most("tools", tool, AGENT_NAME_MAX_LENGTH)?;
    }
    let listed = tools.iter().map(|tool| format!("{tool}{TOOLS_SEPARATOR}")).collect();
    let read_back = parse_tools(Some(AgentTools::Listed(listed)));
    if !read_back.iter().eq(tools.iter().map(|tool| tool.trim())) {
        return Err("tools: a tool's brackets must be closed, with no comma outside them".to_owned());
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::check_tools;

    fn check(tools: &[&str]) -> Result<(), String> {
        check_tools(&tools.iter().map(|tool| (*tool).to_owned()).collect::<Vec<_>>())
    }

    #[test]
    fn takes_tools_that_read_back_as_they_were_given() {
        assert_eq!(check(&[]), Ok(()));
        assert_eq!(
            check(&["Read", " Bash(git add:*, git commit:*) ", "mcp__office"]),
            Ok(())
        );
    }

    #[test]
    fn refuses_tools_that_would_read_back_as_others_or_too_many() {
        assert!(check(&["Read, Write"]).is_err());
        assert!(check(&["Bash(git add", "Read"]).is_err());
        assert!(check(&["Read", "Bash(git add:*, git commit:*"]).is_err());
        assert!(check(&[" "]).is_err());
        assert!(check(&["a".repeat(201).as_str()]).is_err());
        assert!(check(&["Read"; 101]).is_err());
    }
}
