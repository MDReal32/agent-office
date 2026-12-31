use std::path::PathBuf;
use std::sync::Arc;

use indexmap::IndexMap;

use super::running_sessions::RunningSessions;
use crate::claude::claude_starter::ClaudeStarter;
use crate::events::office_event_bus::OfficeEventBus;
use crate::floor_plan::floor_plan_service::FloorPlanService;
use crate::history::chat_image_store_service::ChatImageStoreService;
use crate::history::office_history_service::OfficeHistoryService;
use crate::roster::agent_files_service::AgentFilesService;
use crate::roster::office_rooms_service::OfficeRoomsService;
use crate::roster::office_tools_server::OfficeToolsServer;
use crate::settings::environment::Environment;
use crate::work::flow::work_tools::WorkTools;
use crate::work::office_log::log_scope::LogScope;
use crate::work::office_log::log_server::LogServer;
use crate::workspace::writer_config::WriterConfig;

/// What every office session is started, drawn and remembered with.
#[derive(Debug, Clone)]
pub struct SessionTools {
    /// The office's own folder, which holds the repositories of a home.
    pub office_root: Arc<PathBuf>,
    pub workspace_root: Arc<PathBuf>,
    pub agent_environment: Arc<Environment>,
    pub claude: ClaudeStarter,
    pub writers: Arc<IndexMap<String, WriterConfig>>,
    pub floor_plan: Arc<FloorPlanService>,
    pub events: Arc<OfficeEventBus>,
    pub history: OfficeHistoryService,
    pub images: ChatImageStoreService,
    pub agent_files: Arc<AgentFilesService>,
    pub rooms: Arc<OfficeRoomsService>,
    pub work: Arc<WorkTools>,
    pub running: RunningSessions,
}

impl SessionTools {
    /// The office's own tools, for the session of `actor_id`.
    pub fn office_tools_for(&self, actor_id: &str) -> OfficeToolsServer {
        OfficeToolsServer {
            proposed_by: actor_id.to_owned(),
            events: self.events.clone(),
            agent_files: self.agent_files.clone(),
            rooms: self.rooms.clone(),
        }
    }

    /// The office's log, for a session of that `scope`.
    pub fn log_for(&self, scope: LogScope) -> LogServer {
        LogServer {
            tools: self.work.clone(),
            scope,
        }
    }
}
