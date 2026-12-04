use std::path::PathBuf;
use std::sync::Arc;

use crate::auth::access_tokens_service::AccessTokensService;
use crate::auth::auth_service::AuthService;
use crate::auth::superadmin_service::SuperadminService;
use crate::database::office_database::OfficeDatabase;
use crate::events::office_event_bus::OfficeEventBus;
use crate::floor_plan::floor_plan_service::FloorPlanService;
use crate::office::founder_desks_service::FounderDesksService;
use crate::settings::office_settings::OfficeSettings;
use crate::workspace::office_config::OfficeConfig;

/// What the routes share, read once at start: the workspace, its `office.yml`, the settings, the
/// database and the services over them. Nest's global providers become its fields.
#[derive(Debug, Clone)]
pub struct OfficeState {
    pub workspace_root: Arc<PathBuf>,
    pub config: Arc<OfficeConfig>,
    pub settings: Arc<OfficeSettings>,
    pub database: OfficeDatabase,
    pub access_tokens: Arc<AccessTokensService>,
    pub superadmin: Arc<SuperadminService>,
    pub auth: Arc<AuthService>,
    pub events: Arc<OfficeEventBus>,
    pub floor_plan: Arc<FloorPlanService>,
    pub founder_desks: Arc<FounderDesksService>,
}
