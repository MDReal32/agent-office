use crate::work::tasks::feature::Feature;
use crate::work::text::one_line::one_line;

/// What a task is called in Discord, at most `limit` characters long.
pub fn name_task(feature: &Feature, limit: usize) -> String {
    format!("#{} {}", feature.id, one_line(&feature.title))
        .chars()
        .take(limit)
        .collect()
}
