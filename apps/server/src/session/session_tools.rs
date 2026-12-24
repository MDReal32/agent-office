use std::path::PathBuf;
use std::sync::Arc;

use indexmap::IndexMap;

use crate::claude::claude_starter::ClaudeStarter;
use crate::events::office_event_bus::OfficeEventBus;
use crate::floor_plan::floor_plan_service::FloorPlanService;
use crate::history::chat_image_store_service::ChatImageStoreService;
use crate::history::office_history_service::OfficeHistoryService;
use crate::settings::environment::Environment;
use crate::workspace::writer_config::WriterConfig;

/// What every office session is started, drawn and remembered with.
#[derive(Debug, Clone)]
pub struct SessionTools {
    pub workspace_root: Arc<PathBuf>,
    pub agent_environment: Arc<Environment>,
    pub claude: ClaudeStarter,
    pub writers: Arc<IndexMap<String, WriterConfig>>,
    pub floor_plan: Arc<FloorPlanService>,
    pub events: Arc<OfficeEventBus>,
    pub history: OfficeHistoryService,
    pub images: ChatImageStoreService,
}
