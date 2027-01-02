use super::constants::{PREPARATION_VERSION, PROJECT_PREPARATIONS};
use super::project_preparation::ProjectPreparation;
use super::project_preparations::ProjectPreparations;
use crate::work::flow::work_tools::WorkTools;

pub fn note_prepared(tools: &WorkTools, project: &str, note: String) -> rusqlite::Result<()> {
    tools
        .store
        .change_value(PROJECT_PREPARATIONS, |preparations: &mut ProjectPreparations| {
            let preparation = ProjectPreparation {
                version: PREPARATION_VERSION,
                note,
                ..ProjectPreparation::default()
            };
            preparations.insert(project.to_owned(), preparation);
        })
}
