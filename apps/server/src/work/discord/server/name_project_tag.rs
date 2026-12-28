use super::constants::TAG_NAME_LIMIT;

/// The tag of a project's ideas.
pub fn name_project_tag(project: &str) -> String {
    project.chars().take(TAG_NAME_LIMIT).collect()
}
