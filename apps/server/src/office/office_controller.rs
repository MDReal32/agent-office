use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::http::header;
use axum::response::IntoResponse;
use axum::response::Sse;
use axum::response::sse::{Event, KeepAlive};
use axum::routing::{get, post};
use axum::{Json, Router};

use super::build_event_stream::build_event_stream;
use super::constants::{CHAT_IMAGE_CACHE_CONTROL, HEARTBEAT_EVENT, STREAM_HEARTBEAT};
use super::send_message::SendMessage;
use super::send_message_response::SendMessageResponse;
use crate::access::founder_desk_id::FounderDeskId;
use crate::app::office_state::OfficeState;
use crate::events::office_event::OfficeEvent;
use crate::exceptions::http_exception::HttpException;
use crate::floor_plan::floor_plan::FloorPlan;
use crate::limits::plan_limits::PlanLimits;
use crate::validation::valid_json::ValidJson;

/// `GET /v1/floor-plan`, `GET /v1/events`, `POST /v1/messages`, `GET /v1/images/{image_id}` and
/// `GET /v1/limits`.
pub fn office_controller() -> Router<OfficeState> {
    Router::new()
        .route("/v1/floor-plan", get(current_floor_plan))
        .route("/v1/events", get(stream_events))
        .route("/v1/messages", post(send_message))
        .route("/v1/images/{image_id}", get(chat_image))
        .route("/v1/limits", get(plan_limits))
}

async fn current_floor_plan(State(state): State<OfficeState>) -> Json<FloorPlan> {
    Json(state.floor_plan.current())
}

async fn plan_limits(State(state): State<OfficeState>) -> Json<PlanLimits> {
    Json(state.limits.read().await)
}

/// A founder sits at their desk for as long as one of their event streams stays open. The replay ends
/// with the floor plan as it is now: a plan changed since the page read it, or a desk that came and
/// went in the replay, would otherwise leave the page with an office that is no more.
async fn stream_events(
    State(state): State<OfficeState>,
    FounderDeskId(founder_desk_id): FounderDeskId,
) -> Sse<impl futures_util::Stream<Item = Result<Event, std::convert::Infallible>>> {
    let mut subscription = state.events.subscribe();
    subscription.replay.push(OfficeEvent::FloorPlanChanged {
        floor_plan: state.floor_plan.current(),
    });
    let attendance = state.founder_desks.attend(&founder_desk_id);

    Sse::new(build_event_stream(subscription, attendance)).keep_alive(
        KeepAlive::new()
            .interval(STREAM_HEARTBEAT)
            .event(Event::default().event(HEARTBEAT_EVENT).data("")),
    )
}

async fn send_message(
    State(state): State<OfficeState>,
    FounderDeskId(founder_desk_id): FounderDeskId,
    ValidJson(message): ValidJson<SendMessage>,
) -> Result<(StatusCode, Json<SendMessageResponse>), HttpException> {
    Ok((StatusCode::ACCEPTED, Json(state.chat.send(&founder_desk_id, &message)?)))
}

async fn chat_image(
    State(state): State<OfficeState>,
    Path(image_id): Path<String>,
) -> Result<impl IntoResponse, HttpException> {
    let image = state.images.read(&image_id)?;

    Ok((
        [
            (header::CONTENT_TYPE, image.media_type.as_str()),
            (header::CACHE_CONTROL, CHAT_IMAGE_CACHE_CONTROL),
        ],
        image.bytes,
    ))
}
