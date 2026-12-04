use std::sync::Arc;

use super::office_state::OfficeState;
use super::office_state_error::OfficeStateError;
use super::office_state_sources::OfficeStateSources;
use crate::activity::activity_service::ActivityService;
use crate::auth::access_tokens_service::AccessTokensService;
use crate::auth::auth_service::AuthService;
use crate::auth::github_sign_ins_service::GithubSignInsService;
use crate::auth::superadmin_service::SuperadminService;
use crate::events::office_event_bus::OfficeEventBus;
use crate::floor_plan::floor_plan_loader_service::FloorPlanLoaderService;
use crate::floor_plan::floor_plan_service::FloorPlanService;
use crate::floor_plan::load_floor_plan::load_floor_plan;
use crate::github::find_github_app::find_github_app;
use crate::history::chat_image_store_service::ChatImageStoreService;
use crate::history::office_history_service::OfficeHistoryService;
use crate::office::founder_desks_service::FounderDesksService;
use crate::roster::agent_files_service::AgentFilesService;
use crate::roster::office_rooms_service::OfficeRoomsService;

/// The services over what the office read at start, wired together as Nest's modules wired them, with
/// the floor plan read from the workspace and the chat from the database.
pub fn build_office_state(sources: OfficeStateSources) -> Result<OfficeState, OfficeStateError> {
    let events = Arc::new(OfficeEventBus::default());
    let floor_plan = Arc::new(FloorPlanService::new(load_floor_plan(&sources.workspace_root)?));
    let founder_desks = Arc::new(FounderDesksService::new(floor_plan.clone(), events.clone()));
    let workspace_root = Arc::new(sources.workspace_root);
    let floor_plan_loader = Arc::new(FloorPlanLoaderService::new(
        workspace_root.clone(),
        floor_plan.clone(),
        events.clone(),
    ));
    let agent_files = Arc::new(AgentFilesService::new(
        workspace_root.join(&sources.config.agents),
        sources.config.coordinator.agent.clone(),
        floor_plan_loader.clone(),
    ));
    let rooms = Arc::new(OfficeRoomsService::new(workspace_root.clone(), floor_plan_loader));
    let history = OfficeHistoryService::new(sources.database.clone());
    let images = ChatImageStoreService::new(sources.database.clone());
    let activity = Arc::new(ActivityService::new(
        floor_plan.clone(),
        events.clone(),
        images.clone(),
        &history.read_chat()?,
    ));
    let access_tokens = Arc::new(AccessTokensService::new(sources.database.clone()));
    let superadmin = Arc::new(SuperadminService::new(sources.database.clone()));
    let auth = Arc::new(AuthService {
        access_tokens: access_tokens.clone(),
        github_sign_ins: Arc::new(GithubSignInsService::default()),
        github: Arc::new(sources.github),
        superadmin: superadmin.clone(),
        github_app: find_github_app(sources.config.sign_in.github_org.as_deref(), &sources.settings),
    });

    Ok(OfficeState {
        workspace_root,
        config: Arc::new(sources.config),
        settings: Arc::new(sources.settings),
        database: sources.database,
        access_tokens,
        activity,
        agent_files,
        superadmin,
        auth,
        events,
        floor_plan,
        founder_desks,
        history,
        images,
        rooms,
    })
}
