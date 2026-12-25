/// What a note about a feature is about, so it can be taken back when it no longer matters.
pub fn feature_topic(id: i64) -> String {
    format!("feature-{id}")
}
