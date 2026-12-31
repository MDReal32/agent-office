use super::preparation_overview::PreparationOverview;
use super::preparation_state::PreparationState;
use super::project_preparation::ProjectPreparation;

pub fn describe_preparation(
    preparation: &ProjectPreparation,
    is_running: bool,
    is_paused: bool,
    may_start: bool,
) -> PreparationOverview {
    let (state, note) = if is_running {
        (
            PreparationState::Running,
            "Reads the project and puts its rules in order.".to_owned(),
        )
    } else if preparation.is_done() {
        (PreparationState::Done, preparation.note.clone())
    } else if preparation.has_failed() {
        (
            PreparationState::Failed,
            format!(
                "It didn't work: {}. The office tries again with the project's first task or at its next start.",
                preparation.note.trim_end_matches('.')
            ),
        )
    } else if is_paused {
        (PreparationState::Waiting, "Paused.".to_owned())
    } else if !may_start {
        (
            PreparationState::Waiting,
            "Waits until Claude's limit has room again.".to_owned(),
        )
    } else if preparation.tries > 0 {
        (PreparationState::Waiting, "Tries again in a moment.".to_owned())
    } else {
        (PreparationState::Waiting, "Waits for its turn.".to_owned())
    };

    PreparationOverview { state, note }
}
