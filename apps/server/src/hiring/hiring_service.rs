use std::path::PathBuf;
use std::sync::Arc;

use serde_norway::Mapping;

use super::constants::CLOSED_PULL_REQUEST;
use super::exceptions::hire_pending::hire_pending;
use super::exceptions::hire_under_way::hire_under_way;
use super::hire::Hire;
use super::hire_change::HireChange;
use super::hire_describer_service::HireDescriberService;
use super::hire_pull_request_service::HirePullRequestService;
use super::hire_store_service::HireStoreService;
use super::hires_under_way::HiresUnderWay;
use crate::events::chat_message_event::ChatMessageEvent;
use crate::events::office_event::OfficeEvent;
use crate::events::office_event_bus::OfficeEventBus;
use crate::exceptions::http_exception::HttpException;
use crate::exceptions::internal_server_error::internal_server_error;
use crate::floor_plan::constants::AGENT_FILE_EXTENSION;
use crate::floor_plan::floor_plan_loader_service::FloorPlanLoaderService;
use crate::floor_plan::pull_request_link::PullRequestLink;
use crate::programs::constants::GITHUB_CLI;
use crate::programs::program_runner::ProgramRunner;
use crate::roster::agent_draft::AgentDraft;
use crate::roster::agent_files_service::AgentFilesService;
use crate::roster::constants::HR_AGENT_ID;
use crate::roster::format_agent_file::format_agent_file;
use crate::roster::office_rooms_service::OfficeRoomsService;
use crate::roster::plan_department_room::plan_department_room;

/// Hires a new agent the founders saved: HR writes the words, the office opens the pull request that
/// adds the agent's file and its room, and HR announces it in her chat. Saving is the founders'
/// approval, so nothing more is asked. The agent waits on the floor plan until its file is in the
/// workspace, and leaves it if the pull request is closed unmerged.
#[derive(Debug)]
pub struct HiringService {
    pub workspace_root: Arc<PathBuf>,
    pub agents_directory: PathBuf,
    pub programs: ProgramRunner,
    pub agent_files: Arc<AgentFilesService>,
    pub rooms: Arc<OfficeRoomsService>,
    pub store: HireStoreService,
    pub under_way: HiresUnderWay,
    pub describer: HireDescriberService,
    pub pull_requests: HirePullRequestService,
    pub floor_plan_loader: Arc<FloorPlanLoaderService>,
    pub events: Arc<OfficeEventBus>,
}

impl HiringService {
    /// Runs to its end even when the page that asked goes away, so no worktree is left behind.
    pub async fn hire(self: Arc<Self>, draft: AgentDraft) -> Result<PullRequestLink, HttpException> {
        tokio::spawn(async move { self.open_pull_request(draft.trimmed()).await })
            .await
            .map_err(internal_server_error)?
    }

    /// Lets go of every hire whose agent is in the workspace by now, or whose pull request was closed.
    pub async fn check_hires(&self) -> Result<(), HttpException> {
        let mut is_changed = false;
        for hire in self.store.list().map_err(internal_server_error)? {
            if self.has_arrived(&hire) || self.is_closed(&hire).await {
                self.store.remove(&hire.agent.id).map_err(internal_server_error)?;
                is_changed = true;
            }
        }
        if is_changed {
            self.floor_plan_loader.reload()?;
        }

        Ok(())
    }

    async fn open_pull_request(&self, draft: AgentDraft) -> Result<PullRequestLink, HttpException> {
        let AgentDraft { room_id, agent } = draft;
        self.agent_files.check_new_id(&agent.id)?;
        let _under_way = self
            .under_way
            .start(&agent.id)
            .ok_or_else(|| hire_under_way(&agent.id))?;
        let hires = self.store.list().map_err(internal_server_error)?;
        if let Some(pending) = hires.iter().find(|hire| hire.agent.id == agent.id) {
            return Err(hire_pending(&agent.id, &pending.pull_request.url));
        }
        let room = plan_department_room(&self.rooms.list()?, room_id.as_deref(), agent.department.as_deref())?;
        let change = HireChange {
            agent_path: self
                .agents_directory
                .join(format!("{}.{AGENT_FILE_EXTENSION}", agent.id)),
            agent_file: format_agent_file(&agent, &Mapping::new()).map_err(internal_server_error)?,
            room,
        };
        let base_branch = self.pull_requests.read_base_branch().await?;
        let description = self.describer.describe(&change, &base_branch).await?;
        let pull_request = self.pull_requests.open(&change, &base_branch, &description).await?;

        self.store
            .add(&Hire {
                agent,
                room: change.room,
                pull_request: pull_request.clone(),
            })
            .map_err(internal_server_error)?;
        self.floor_plan_loader.reload()?;
        self.events.publish(OfficeEvent::ChatMessage(ChatMessageEvent {
            actor_id: HR_AGENT_ID.to_owned(),
            text: format!("{}\n\n{}", description.announcement, pull_request.url),
            conversation_id: Some(HR_AGENT_ID.to_owned()),
            image_ids: None,
        }));

        Ok(pull_request)
    }

    fn has_arrived(&self, hire: &Hire) -> bool {
        self.workspace_root
            .join(&self.agents_directory)
            .join(format!("{}.{AGENT_FILE_EXTENSION}", hire.agent.id))
            .exists()
    }

    /// A pull request that can't be read, such as while the machine is offline, is taken as open.
    async fn is_closed(&self, hire: &Hire) -> bool {
        let arguments = [
            "pr",
            "view",
            &hire.pull_request.url,
            "--json",
            "state",
            "--jq",
            ".state",
        ];
        match self.programs.run(GITHUB_CLI, &arguments, &self.workspace_root).await {
            Ok(state) => state == CLOSED_PULL_REQUEST,
            Err(error) => {
                tracing::warn!(agent_id = hire.agent.id, %error, "a hire's pull request couldn't be checked");
                false
            }
        }
    }
}
