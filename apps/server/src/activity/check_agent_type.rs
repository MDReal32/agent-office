use super::check_activity_name::check_activity_name;
use crate::roster::constants::RESERVED_AGENT_PREFIXES;

/// Why `agent_type` can't be `field`, the name of a subagent: it can't be a name at all, or it is one
/// the office keeps for a founder's or a session's desk, where the subagent would pass for them.
pub fn check_agent_type(field: &str, agent_type: &str) -> Result<(), String> {
    check_activity_name(field, agent_type)?;
    if agent_type.trim() != agent_type {
        return Err(format!("{field}: must not start or end with a space"));
    }
    let lowercase = agent_type.to_lowercase();
    if let Some(prefix) = RESERVED_AGENT_PREFIXES
        .iter()
        .find(|prefix| lowercase.starts_with(*prefix))
    {
        return Err(format!("{field}: no agent's name may start with {prefix}"));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::check_agent_type;

    #[test]
    fn refuses_the_names_of_founders_and_sessions_desks() {
        assert_eq!(check_agent_type("agent_type", "Explore"), Ok(()));
        assert_eq!(check_agent_type("agent_type", "co-founder-helper"), Ok(()));
        assert!(check_agent_type("agent_type", "founder-octocat").is_err());
        assert!(check_agent_type("agent_type", "Founder-octocat").is_err());
        assert!(check_agent_type("agent_type", "hr ").is_err());
        assert!(check_agent_type("agent_type", "session-464ad7ab").is_err());
        assert!(check_agent_type("agent_type", "").is_err());
    }
}
