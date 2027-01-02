use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post, put};
use axum::{Json, Router};

use super::agent_draft::AgentDraft;
use super::agent_draft_answer::AgentDraftAnswer;
use super::agent_draft_request::AgentDraftRequest;
use super::agent_edit::AgentEdit;
use super::list_agent_templates::list_agent_templates;
use super::room_edit::RoomEdit;
use super::roster::Roster;
use super::roster_agent::RosterAgent;
use super::roster_room::RosterRoom;
use crate::access::check_superadmin::check_superadmin;
use crate::access::founder_desk_id::FounderDeskId;
use crate::access::superadmin_desk_id::SuperadminDeskId;
use crate::app::office_state::OfficeState;
use crate::exceptions::http_exception::HttpException;
use crate::exceptions::internal_server_error::internal_server_error;
use crate::floor_plan::pull_request_link::PullRequestLink;
use crate::validation::valid_json::ValidJson;

/// The workspace's rooms and agents on the page, under `/v1/roster`. Anyone signed in reads them and
/// hires a new agent, whose pull request is reviewed before it joins. Only the superadmin writes to the
/// workspace directly: changing or removing an agent, and everything about rooms.
pub fn roster_controller() -> Router<OfficeState> {
    Router::new()
        .route("/v1/roster", get(roster))
        .route("/v1/roster/templates", get(agent_templates))
        .route("/v1/roster/agents", post(create_agent))
        .route("/v1/roster/agent-drafts", post(draft_agent))
        .route("/v1/roster/hires", post(hire_agent))
        .route("/v1/roster/agents/{agent_id}", put(update_agent).delete(remove_agent))
        .route("/v1/roster/rooms", post(create_room))
        .route("/v1/roster/rooms/{room_id}", put(update_room).delete(remove_room))
}

async fn roster(State(state): State<OfficeState>, _founder: FounderDeskId) -> Result<Json<Roster>, HttpException> {
    Ok(Json(Roster {
        rooms: state.rooms.list()?,
        agents: state.agent_files.list()?,
        coordinator: state.config.coordinator.agent.clone(),
    }))
}

async fn agent_templates(
    State(state): State<OfficeState>,
    _founder: FounderDeskId,
) -> Result<Json<Vec<RosterAgent>>, HttpException> {
    let names_in_office = state
        .floor_plan
        .current()
        .occupants
        .into_iter()
        .filter_map(|occupant| occupant.person)
        .map(|person| person.name)
        .collect();

    Ok(Json(
        list_agent_templates(&state.company, &names_in_office).map_err(internal_server_error)?,
    ))
}

async fn create_agent(
    State(state): State<OfficeState>,
    _superadmin: SuperadminDeskId,
    ValidJson(agent): ValidJson<RosterAgent>,
) -> Result<(StatusCode, Json<RosterAgent>), HttpException> {
    Ok((StatusCode::CREATED, Json(state.agent_files.create(agent)?)))
}

async fn draft_agent(
    State(state): State<OfficeState>,
    founder_desk_id: FounderDeskId,
    ValidJson(request): ValidJson<AgentDraftRequest>,
) -> Result<Json<AgentDraftAnswer>, HttpException> {
    if request.editing.is_some() {
        check_superadmin(&state, &founder_desk_id)?;
    }

    Ok(Json(state.drafter.draft(request).await?))
}

async fn hire_agent(
    State(state): State<OfficeState>,
    _founder: FounderDeskId,
    ValidJson(draft): ValidJson<AgentDraft>,
) -> Result<(StatusCode, Json<PullRequestLink>), HttpException> {
    Ok((StatusCode::CREATED, Json(state.hiring.hire(draft).await?)))
}

async fn update_agent(
    State(state): State<OfficeState>,
    _superadmin: SuperadminDeskId,
    Path(agent_id): Path<String>,
    ValidJson(edit): ValidJson<AgentEdit>,
) -> Result<Json<RosterAgent>, HttpException> {
    Ok(Json(state.agent_files.update(&agent_id, edit)?))
}

async fn remove_agent(
    State(state): State<OfficeState>,
    _superadmin: SuperadminDeskId,
    Path(agent_id): Path<String>,
) -> Result<StatusCode, HttpException> {
    state.agent_files.remove(&agent_id)?;

    Ok(StatusCode::NO_CONTENT)
}

async fn create_room(
    State(state): State<OfficeState>,
    _superadmin: SuperadminDeskId,
    ValidJson(room): ValidJson<RosterRoom>,
) -> Result<(StatusCode, Json<RosterRoom>), HttpException> {
    Ok((StatusCode::CREATED, Json(state.rooms.create(room)?)))
}

async fn update_room(
    State(state): State<OfficeState>,
    _superadmin: SuperadminDeskId,
    Path(room_id): Path<String>,
    ValidJson(edit): ValidJson<RoomEdit>,
) -> Result<Json<RosterRoom>, HttpException> {
    Ok(Json(state.rooms.update(&room_id, edit)?))
}

async fn remove_room(
    State(state): State<OfficeState>,
    _superadmin: SuperadminDeskId,
    Path(room_id): Path<String>,
) -> Result<StatusCode, HttpException> {
    state.rooms.remove(&room_id)?;

    Ok(StatusCode::NO_CONTENT)
}
