use axum::extract::State;
use axum::response::Sse;
use axum::response::sse::{Event, KeepAlive};
use axum::routing::get;
use axum::{Json, Router};

use super::build_event_stream::build_event_stream;
use super::constants::{HEARTBEAT_EVENT, STREAM_HEARTBEAT};
use crate::access::founder_desk_id::FounderDeskId;
use crate::app::office_state::OfficeState;
use crate::floor_plan::floor_plan::FloorPlan;

/// `GET /v1/floor-plan` and `GET /v1/events`.
pub fn office_controller() -> Router<OfficeState> {
    Router::new()
        .route("/v1/floor-plan", get(current_floor_plan))
        .route("/v1/events", get(stream_events))
}

async fn current_floor_plan(State(state): State<OfficeState>) -> Json<FloorPlan> {
    Json(state.floor_plan.current())
}

/// A founder sits at their desk for as long as one of their event streams stays open.
async fn stream_events(
    State(state): State<OfficeState>,
    FounderDeskId(founder_desk_id): FounderDeskId,
) -> Sse<impl futures_util::Stream<Item = Result<Event, std::convert::Infallible>>> {
    let subscription = state.events.subscribe();
    let attendance = state.founder_desks.attend(&founder_desk_id);

    Sse::new(build_event_stream(subscription, attendance)).keep_alive(
        KeepAlive::new()
            .interval(STREAM_HEARTBEAT)
            .event(Event::default().event(HEARTBEAT_EVENT).data("")),
    )
}
