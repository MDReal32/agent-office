use std::path::PathBuf;
use std::sync::Arc;

use serde::de::DeserializeOwned;
use serde_json::json;

use super::brief_draft::BriefDraft;
use super::brief_draft_schema::brief_draft_schema;
use super::brief_study_step::BriefStudyStep;
use super::brief_topics::BriefTopics;
use super::brief_topics_schema::brief_topics_schema;
use super::build_brief_prompt::build_brief_prompt;
use super::company_brief::CompanyBrief;
use super::constants::{
    BRIEF_BACKUP_MODEL, BRIEF_DENIED_FILES, BRIEF_MODEL, BRIEF_READING_TASK, BRIEF_READING_TOOLS,
    BRIEF_RESEARCH_INSTRUCTIONS, BRIEF_RESEARCH_TOOLS, BRIEF_STEP_TIMEOUT, BRIEF_WRITING_TASK,
};
use super::read_project_history::read_project_history;
use super::research_findings::ResearchFindings;
use super::research_findings_schema::research_findings_schema;
use crate::claude::ask_claude::ask_claude;
use crate::claude::claude_session_options::ClaudeSessionOptions;
use crate::claude::claude_starter::ClaudeStarter;
use crate::claude::effort_level::EffortLevel;
use crate::company::company_facts::CompanyFacts;
use crate::programs::program_runner::ProgramRunner;
use crate::session::constants::PROJECT_SETTING_SOURCE;
use crate::settings::environment::Environment;
use crate::validation::read_checked::read_checked;
use crate::validation::validate::Validate;

/// Has Claude study the company in three sessions: one reads the workspace and names what to look up,
/// one looks it up on the web, and one reads the workspace again and writes the brief. The sessions
/// that read the workspace can't reach the web, and the one on the web sees nothing of the workspace,
/// so no page can make Claude give away what the workspace holds.
#[derive(Debug)]
pub struct BriefStudyService {
    pub workspace_root: Arc<PathBuf>,
    /// Where the history the brief tells of is: the workspace, or each repository of a home.
    pub repositories: Vec<PathBuf>,
    pub agent_environment: Arc<Environment>,
    pub claude: ClaudeStarter,
    pub programs: ProgramRunner,
    pub company: Arc<CompanyFacts>,
}

impl BriefStudyService {
    /// The brief as it should be now, from `current`, or why there is none.
    pub async fn study(
        &self,
        current: Option<&CompanyBrief>,
        on_step: impl Fn(BriefStudyStep),
    ) -> Result<CompanyBrief, String> {
        let mut histories = Vec::new();
        for repository in &self.repositories {
            histories.push(read_project_history(&self.programs, &self.workspace_root, repository).await);
        }
        let build_prompt = |task, findings| {
            build_brief_prompt(task, &self.company, &histories, current, findings).map_err(|error| error.to_string())
        };
        let topics: BriefTopics = self
            .ask(
                ClaudeSessionOptions {
                    output_schema: Some(brief_topics_schema()),
                    ..self.reading_options()
                },
                &build_prompt(BRIEF_READING_TASK, None)?,
            )
            .await?;

        on_step(BriefStudyStep::Researching);
        let research: ResearchFindings = self
            .ask(self.research_options(), &format!("- {}", topics.topics.join("\n- ")))
            .await?;

        on_step(BriefStudyStep::Writing);
        let draft: BriefDraft = self
            .ask(
                ClaudeSessionOptions {
                    output_schema: Some(brief_draft_schema()),
                    ..self.reading_options()
                },
                &build_prompt(BRIEF_WRITING_TASK, Some(&research.findings))?,
            )
            .await?;

        Ok(draft.into())
    }

    async fn ask<T: DeserializeOwned + Validate>(
        &self,
        options: ClaudeSessionOptions,
        prompt: &str,
    ) -> Result<T, String> {
        ask_claude(&self.claude, options, prompt, BRIEF_STEP_TIMEOUT)
            .await
            .and_then(read_checked)
    }

    /// No tool is allowed ahead of time: Claude Code lets a session read the folder it runs in, and asks
    /// before it reads anything else, which a one-off session is refused.
    fn reading_options(&self) -> ClaudeSessionOptions {
        ClaudeSessionOptions {
            setting_sources: vec![PROJECT_SETTING_SOURCE.to_owned()],
            tools: Some(BRIEF_READING_TOOLS.map(str::to_owned).to_vec()),
            settings: Some(json!({ "permissions": { "deny": BRIEF_DENIED_FILES } })),
            ..self.options()
        }
    }

    fn research_options(&self) -> ClaudeSessionOptions {
        let tools = BRIEF_RESEARCH_TOOLS.map(str::to_owned).to_vec();

        ClaudeSessionOptions {
            tools: Some(tools.clone()),
            allowed_tools: tools,
            system_prompt: Some(BRIEF_RESEARCH_INSTRUCTIONS.to_owned()),
            output_schema: Some(research_findings_schema()),
            ..self.options()
        }
    }

    fn options(&self) -> ClaudeSessionOptions {
        ClaudeSessionOptions {
            cwd: self.workspace_root.to_path_buf(),
            environment: self.agent_environment.as_ref().clone(),
            model: Some(BRIEF_MODEL.to_owned()),
            backup_model: Some(BRIEF_BACKUP_MODEL.to_owned()),
            effort: Some(EffortLevel::Xhigh),
            ..ClaudeSessionOptions::default()
        }
    }
}
