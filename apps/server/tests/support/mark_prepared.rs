use agent_office::app::office_state::OfficeState;
use agent_office::work::preparation::constants::PROJECT_PREPARATIONS;
use agent_office::work::preparation::note_prepared::note_prepared;
use agent_office::work::preparation::project_preparations::ProjectPreparations;

/// Has the office take its projects for prepared, but for those whose preparation it knows.
pub fn mark_prepared(state: &OfficeState) {
    let tools = &state.work.tools;
    let known: ProjectPreparations = tools.store.value(PROJECT_PREPARATIONS).unwrap().unwrap_or_default();
    for project in tools.projects().repositories.keys() {
        if !known.contains_key(project) {
            note_prepared(tools, project, String::new()).unwrap();
        }
    }
}
