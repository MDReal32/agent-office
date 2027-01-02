use super::handoff::Handoff;
use super::handoff_ending::HandoffEnding;
use super::handoff_writer::HandoffWriter;
use crate::work::flow::work_tools::WorkTools;
use crate::work::talk::speaker::Speaker;
use crate::work::tasks::step_note::StepNote;
use crate::work::tasks::work_task::WorkTask;

/// Keeps what a run leaves for the next one on its task.
pub fn note_handoff(
    tools: &WorkTools,
    task: &WorkTask,
    ending: HandoffEnding,
    note: StepNote,
    commit: Option<String>,
) -> rusqlite::Result<()> {
    let writer = HandoffWriter {
        task_id: task.id,
        role: Speaker::of(task.phase),
    };

    tools.handoffs.add(
        writer,
        Handoff {
            id: 0,
            phase: task.phase,
            ending,
            note,
            feedback: task.feedback.clone(),
            commit,
            written_at: tools.clock.now(),
        },
    )
}
