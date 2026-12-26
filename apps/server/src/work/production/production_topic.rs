/// What a note about a project's running product is about, and the name its trouble is kept under.
pub fn production_topic(project: &str) -> String {
    format!("production-{project}")
}
