use super::constants::{PROJECT_TOPIC_END, PROJECT_TOPIC_START};

/// The topic of a project's channel.
pub fn write_project_topic(project: &str) -> String {
    format!("{PROJECT_TOPIC_START}{project}{PROJECT_TOPIC_END}")
}
