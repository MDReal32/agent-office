use std::path::PathBuf;
use std::sync::Arc;

use super::agent_draft::AgentDraft;
use super::agent_draft_answer::AgentDraftAnswer;
use super::agent_draft_answer_schema::agent_draft_answer_schema;
use super::agent_draft_context::AgentDraftContext;
use super::agent_draft_request::AgentDraftRequest;
use super::agent_files_service::AgentFilesService;
use super::build_agent_draft_prompt::build_agent_draft_prompt;
use super::constants::{AGENT_DRAFT_INSTRUCTIONS, AGENT_DRAFT_MODEL, AGENT_DRAFT_TIMEOUT};
use super::exceptions::agent_draft_failed::agent_draft_failed;
use super::exceptions::agent_not_found::agent_not_found;
use super::office_rooms_service::OfficeRoomsService;
use super::read_project_notes::read_project_notes;
use crate::brief::brief_places::BriefPlaces;
use crate::brief::read_company_brief::read_company_brief;
use crate::claude::ask_claude::ask_claude;
use crate::claude::claude_session_options::ClaudeSessionOptions;
use crate::claude::claude_starter::ClaudeStarter;
use crate::company::company_facts::CompanyFacts;
use crate::exceptions::http_exception::HttpException;
use crate::exceptions::internal_server_error::internal_server_error;
use crate::settings::environment::Environment;
use crate::validation::read_checked::read_checked;

/// Shapes an agent with Claude in a conversation: a new one from a person's own words, or a saved one
/// the superadmin wants changed. The answer is only shown, never saved: the page holds it in the
/// agent form to be checked and saved. The company brief helps only where there is one: several are of different products. A department another room already holds keeps that room, and a
/// saved agent keeps its id.
#[derive(Debug)]
pub struct AgentDrafterService {
    pub workspace_root: Arc<PathBuf>,
    pub brief_places: Arc<BriefPlaces>,
    pub agent_environment: Arc<Environment>,
    pub claude: ClaudeStarter,
    pub coordinator: String,
    pub company: Arc<CompanyFacts>,
    pub agent_files: Arc<AgentFilesService>,
    pub rooms: Arc<OfficeRoomsService>,
}

impl AgentDrafterService {
    pub async fn draft(&self, request: AgentDraftRequest) -> Result<AgentDraftAnswer, HttpException> {
        let (edited, others): (Vec<_>, Vec<_>) = self
            .agent_files
            .list()?
            .into_iter()
            .partition(|agent| Some(&agent.id) == request.editing.as_ref());
        if let Some(agent_id) = &request.editing
            && edited.is_empty()
        {
            return Err(agent_not_found(agent_id));
        }

        let rooms = self.rooms.list()?;
        let project_notes = read_project_notes(&self.workspace_root).map_err(internal_server_error)?;
        let company_brief = match self.brief_places.current().as_slice() {
            [place] => read_company_brief(&place.root)?,
            _ => None,
        };
        let prompt = build_agent_draft_prompt(&AgentDraftContext {
            request: &request,
            rooms: &rooms,
            agents: &others,
            coordinator: &self.coordinator,
            company: &self.company,
            company_brief: company_brief.as_ref().map(|brief| brief.text.as_str()),
            project_notes: project_notes.as_deref(),
        })
        .map_err(internal_server_error)?;
        let answer = self.ask(&prompt).await?;
        let mut agent = answer.agent;
        if let Some(agent_id) = request.editing {
            agent.id = agent_id;
        }
        let draft = AgentDraft {
            room_id: answer.room_id,
            agent,
        }
        .settled(&rooms);

        Ok(AgentDraftAnswer {
            reply: answer.reply.trim().to_owned(),
            room_id: draft.room_id,
            agent: draft.agent,
        })
    }

    /// Drafting reads nothing and runs nothing: it has no tools and none of the workspace's or
    /// founder's settings, and answers only in the form asked for.
    async fn ask(&self, prompt: &str) -> Result<AgentDraftAnswer, HttpException> {
        let options = ClaudeSessionOptions {
            cwd: self.workspace_root.to_path_buf(),
            environment: self.agent_environment.as_ref().clone(),
            tools: Some(Vec::new()),
            model: Some(AGENT_DRAFT_MODEL.to_owned()),
            system_prompt: Some(AGENT_DRAFT_INSTRUCTIONS.to_owned()),
            output_schema: Some(agent_draft_answer_schema()),
            ..ClaudeSessionOptions::default()
        };

        ask_claude(&self.claude, options, prompt, AGENT_DRAFT_TIMEOUT)
            .await
            .and_then(read_checked)
            .map_err(|reason| agent_draft_failed(&reason))
    }
}
