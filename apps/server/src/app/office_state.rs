use std::path::PathBuf;
use std::sync::Arc;

use crate::access::hook_key::HookKey;
use crate::activity::activity_service::ActivityService;
use crate::auth::access_tokens_service::AccessTokensService;
use crate::auth::auth_service::AuthService;
use crate::auth::superadmin_service::SuperadminService;
use crate::brief::company_brief_service::CompanyBriefService;
use crate::company::company_facts::CompanyFacts;
use crate::connect::repository_connector_service::RepositoryConnectorService;
use crate::connect::repository_disconnector_service::RepositoryDisconnectorService;
use crate::database::office_database::OfficeDatabase;
use crate::events::office_event_bus::OfficeEventBus;
use crate::floor_plan::floor_plan_service::FloorPlanService;
use crate::hiring::hiring_service::HiringService;
use crate::history::chat_image_store_service::ChatImageStoreService;
use crate::history::office_history_service::OfficeHistoryService;
use crate::limits::limits_service::LimitsService;
use crate::office::chat_service::ChatService;
use crate::office::founder_desks_service::FounderDesksService;
use crate::roster::agent_drafter_service::AgentDrafterService;
use crate::roster::agent_files_service::AgentFilesService;
use crate::roster::office_rooms_service::OfficeRoomsService;
use crate::session::office_session_service::OfficeSessionService;
use crate::settings::office_settings::OfficeSettings;
use crate::update::update_service::UpdateService;
use crate::work::service::work_service::WorkService;
use crate::workspace::office_config::OfficeConfig;
use crate::workspace::office_layout::OfficeLayout;

/// What the routes share, read once at start: the workspace, its `office.yml`, the settings, the
/// database and the services over them. Nest's global providers become its fields.
#[derive(Debug, Clone)]
pub struct OfficeState {
    pub layout: Arc<OfficeLayout>,
    pub workspace_root: Arc<PathBuf>,
    pub config: Arc<OfficeConfig>,
    pub company: Arc<CompanyFacts>,
    pub settings: Arc<OfficeSettings>,
    pub database: OfficeDatabase,
    pub access_tokens: Arc<AccessTokensService>,
    pub hook_key: HookKey,
    pub activity: Arc<ActivityService>,
    pub agent_files: Arc<AgentFilesService>,
    pub superadmin: Arc<SuperadminService>,
    pub auth: Arc<AuthService>,
    pub brief: Arc<CompanyBriefService>,
    pub chat: Arc<ChatService>,
    /// Connects further repositories, in an office home alone.
    pub connector: Option<Arc<RepositoryConnectorService>>,
    /// Takes repositories out again, in an office home alone.
    pub disconnector: Option<Arc<RepositoryDisconnectorService>>,
    pub events: Arc<OfficeEventBus>,
    pub floor_plan: Arc<FloorPlanService>,
    pub founder_desks: Arc<FounderDesksService>,
    pub drafter: Arc<AgentDrafterService>,
    pub hiring: Arc<HiringService>,
    pub history: OfficeHistoryService,
    pub images: ChatImageStoreService,
    pub limits: Arc<LimitsService>,
    pub pm: Arc<OfficeSessionService>,
    pub rooms: Arc<OfficeRoomsService>,
    /// Keeps the office on its own newest version, when its `office.yml` says how.
    pub updates: Option<Arc<UpdateService>>,
    pub work: Arc<WorkService>,
}
