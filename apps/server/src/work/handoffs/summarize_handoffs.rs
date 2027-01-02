use std::path::Path;

use super::build_summary_prompt::build_summary_prompt;
use super::constants::{HANDOFFS_PER_SUMMARY, SUMMARY_INSTRUCTIONS};
use super::handoff::Handoff;
use super::handoff_summary::HandoffSummary;
use super::handoff_writer::HandoffWriter;
use super::names_a_failure::names_a_failure;
use super::read_history::read_history;
use super::summary_answer::SummaryAnswer;
use crate::work::flow::choose_step_agent::choose_step_agent;
use crate::work::flow::work_tools::WorkTools;
use crate::work::repository::project_repository::ProjectRepository;
use crate::work::talk::ask_reader::ask_reader;
use crate::work::talk::reading_task::ReadingTask;

/// Has a fresh run that may touch nothing sum up the oldest handoffs, once there are enough of them.
/// They are kept, and until there is a summary the next run reads them all.
pub async fn summarize_handoffs(
    tools: &WorkTools,
    repository: &ProjectRepository,
    writer: HandoffWriter,
    title: &str,
    clone: &Path,
) -> Result<(), String> {
    let history = read_history(&tools.handoffs, writer).map_err(|error| error.to_string())?;
    let Some(oldest) = history.handoffs.get(..HANDOFFS_PER_SUMMARY) else {
        return Ok(());
    };
    let first_run = history.first_open_run();
    let task = ReadingTask {
        agent: choose_step_agent(tools, &repository.name, writer.role, None),
        folder: clone.to_path_buf(),
        allowed: &[],
        instructions: SUMMARY_INSTRUCTIONS.to_owned(),
        schema: SummaryAnswer::schema(),
        prompt: build_summary_prompt(title, first_run, oldest),
    };
    let answer = ask_reader(tools, repository, task).await?;
    let summary: SummaryAnswer = serde_json::from_value(answer).map_err(|error| error.to_string())?;
    if loses_failures(oldest, &summary) {
        return Err("the summary leaves out what failed".to_owned());
    }
    let summary = HandoffSummary {
        first_run,
        last_run: first_run + oldest.len() - 1,
        last_handoff_id: oldest.last().map_or(0, |handoff| handoff.id),
        summary,
    };

    tools
        .handoffs
        .add_summary(writer, &summary)
        .map_err(|error| error.to_string())
}

fn loses_failures(handoffs: &[Handoff], summary: &SummaryAnswer) -> bool {
    summary.failed_attempts.is_empty()
        && handoffs
            .iter()
            .any(|handoff| names_a_failure(&handoff.note.failed_attempts))
}
