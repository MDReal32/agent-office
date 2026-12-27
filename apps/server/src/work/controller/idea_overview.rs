use serde::Serialize;

use crate::work::ideas::idea::Idea;
use crate::work::ideas::idea_state::IdeaState;

/// One idea as the page shows it, with the newest version of it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IdeaOverview {
    pub id: i64,
    pub project: String,
    pub title: String,
    pub state: IdeaState,
    pub text: String,
}

impl From<Idea> for IdeaOverview {
    fn from(idea: Idea) -> Self {
        let text = idea
            .words
            .get(idea.newest_version())
            .map(|word| word.text.clone())
            .unwrap_or_default();

        Self {
            id: idea.id,
            project: idea.project,
            title: idea.title,
            state: idea.state,
            text,
        }
    }
}
