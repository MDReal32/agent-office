use serde_json::Value;

use super::turn::Turn;
use crate::events::constants::OFFICE_WORK_PREFIX;
use crate::events::office_event::OfficeEvent;
use crate::events::work_finished_status::WorkFinishedStatus;
use crate::work::flow::work_tools::WorkTools;
use crate::work::steps::draw_work_started::draw_work_started;

/// Draws a colleague at work for as long as it thinks about what to say. What it says stays in the
/// feature's thread, so it leaves no report.
pub async fn draw_talk(
    tools: &WorkTools,
    turn: &Turn,
    desk: &str,
    talk: impl Future<Output = Result<Value, String>>,
) -> Result<Value, String> {
    let feature = &turn.feature;
    let work_id = format!("{OFFICE_WORK_PREFIX}talk-{}-{}", feature.id, tools.clock.now());
    let events = &tools.chat.events;
    draw_work_started(
        events,
        &tools.floor_plan,
        desk,
        &work_id,
        &format!("{}: talks about {}", feature.project, feature.title),
    );
    let answer = talk.await;
    events.publish(OfficeEvent::WorkFinished {
        actor_id: desk.to_owned(),
        task_id: work_id,
        status: if answer.is_ok() {
            WorkFinishedStatus::Completed
        } else {
            WorkFinishedStatus::Failed
        },
        summary: String::new(),
        usage: None,
        session_id: None,
    });

    answer
}
