use super::agent_draft_context::AgentDraftContext;
use super::describe_company::describe_company;
use super::describe_draft_message::describe_draft_message;
use super::describe_office_agent::describe_office_agent;
use super::describe_office_room::describe_office_room;

pub fn build_agent_draft_prompt(context: &AgentDraftContext) -> Result<String, serde_json::Error> {
    let lines = |described: Vec<String>| described.join("\n");
    let mut parts = vec![
        if context.rooms.is_empty() {
            "The office has no rooms yet.".to_owned()
        } else {
            let rooms = lines(context.rooms.iter().map(describe_office_room).collect());
            format!("The office's rooms and their departments:\n{rooms}")
        },
        format!(
            "The office's coordinator is {}, which hands agents their work.",
            context.coordinator
        ),
        if context.agents.is_empty() {
            "The office has no other agents yet.".to_owned()
        } else {
            let agents = lines(context.agents.iter().map(describe_office_agent).collect());
            format!("The office's other agents:\n{agents}")
        },
        describe_company(context.company),
    ];
    if let Some(brief) = context.company_brief {
        parts.push(format!(
            "The company brief:\n<company-brief>\n{brief}\n</company-brief>"
        ));
    }
    if let Some(notes) = context.project_notes {
        parts.push(format!(
            "The workspace's CLAUDE.md:\n<workspace-notes>\n{notes}\n</workspace-notes>"
        ));
    }
    if let Some(agent_id) = &context.request.editing {
        parts.push(format!(
            "The founder is changing the saved agent {agent_id}, whose id stays."
        ));
    }
    if let Some(current) = &context.request.current {
        parts.push(format!(
            "The agent as it stands now:\n{}",
            serde_json::to_string_pretty(current)?
        ));
    }
    let messages = lines(context.request.messages.iter().map(describe_draft_message).collect());
    parts.push(format!("The conversation so far:\n{messages}"));

    Ok(parts.join("\n\n"))
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use serde_json::{Value, json};

    use super::build_agent_draft_prompt;
    use crate::company::company_facts::CompanyFacts;
    use crate::company::read_company_facts::read_company_facts;
    use crate::roster::agent_draft_context::AgentDraftContext;
    use crate::roster::agent_draft_request::AgentDraftRequest;
    use crate::roster::roster_agent::RosterAgent;
    use crate::roster::roster_room::RosterRoom;
    use crate::workspace::office_config::OfficeConfig;

    fn api_programmer() -> Value {
        json!({
            "id": "api-programmer",
            "description": "Builds the API.",
            "department": "backend",
            "model": null,
            "tools": [],
            "person": null,
            "instructions": ""
        })
    }

    fn company() -> CompanyFacts {
        let config: OfficeConfig = serde_norway::from_str("coordinator: {agent: coordinator}").unwrap();

        read_company_facts(&config, Path::new("/work/example-shop"), Some("Asia/Kabul")).unwrap()
    }

    fn request(value: Value) -> AgentDraftRequest {
        serde_json::from_value(value).unwrap()
    }

    #[test]
    fn names_the_rooms_the_coordinator_the_other_agents_the_notes_and_the_conversation() {
        let request = request(json!({
            "messages": [{ "author": "founder", "text": "I want someone for the React page." }],
            "current": null,
            "editing": null
        }));
        let agent: RosterAgent = serde_json::from_value(api_programmer()).unwrap();

        let prompt = build_agent_draft_prompt(&AgentDraftContext {
            request: &request,
            rooms: &[
                RosterRoom {
                    id: "engineering".to_owned(),
                    departments: vec!["frontend".to_owned(), "backend".to_owned()],
                },
                RosterRoom {
                    id: "lab".to_owned(),
                    departments: vec![],
                },
            ],
            agents: &[agent],
            coordinator: "coordinator",
            company: &company(),
            company_brief: None,
            project_notes: Some("Use Yarn."),
        })
        .unwrap();

        assert!(prompt.contains("- engineering: frontend, backend\n- lab: no departments yet"));
        assert!(prompt.contains("The office's coordinator is coordinator"));
        assert!(prompt.contains("- api-programmer (not drawn, backend): Builds the API."));
        assert!(prompt.contains("example-shop works from Afghanistan"));
        assert!(prompt.contains("<workspace-notes>\nUse Yarn.\n</workspace-notes>"));
        assert!(prompt.contains("Founder: I want someone for the React page."));
        assert!(!prompt.contains("as it stands now"));
    }

    #[test]
    fn shows_the_agent_so_far_the_saved_agent_being_changed_and_claudes_own_earlier_replies() {
        let request = request(json!({
            "messages": [
                { "author": "founder", "text": "Change the API programmer." },
                { "author": "claude", "text": "What should change?" },
                { "author": "founder", "text": "Make it read only." }
            ],
            "current": { "roomId": "engineering", "agent": api_programmer() },
            "editing": "api-programmer"
        }));

        let prompt = build_agent_draft_prompt(&AgentDraftContext {
            request: &request,
            rooms: &[],
            agents: &[],
            coordinator: "coordinator",
            company: &company(),
            company_brief: None,
            project_notes: None,
        })
        .unwrap();

        assert!(prompt.contains("The office has no rooms yet."));
        assert!(prompt.contains("The office has no other agents yet."));
        assert!(prompt.contains("changing the saved agent api-programmer, whose id stays"));
        assert!(prompt.contains(r#""roomId": "engineering""#));
        assert!(
            prompt
                .contains("Founder: Change the API programmer.\nYou: What should change?\nFounder: Make it read only.")
        );
        assert!(!prompt.contains("CLAUDE.md"));
    }
}
