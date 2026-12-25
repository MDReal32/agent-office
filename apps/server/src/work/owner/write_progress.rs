use super::constants::{PLAN_LENGTH, PROGRESS_LENGTH, PROGRESS_MESSAGE_LENGTH};
use super::progress_message::ProgressMessage;
use crate::work::release::describe_progress::describe_progress;
use crate::work::tasks::feature::Feature;
use crate::work::tasks::feature_state::FeatureState;
use crate::work::tasks::work_task::WorkTask;
use crate::work::text::hide_secrets::hide_secrets;
use crate::work::text::shorten::shorten;

/// What a progress message says now: its own words, then each feature's plan and how far it is.
pub fn write_progress(message: &ProgressMessage, features: &[Feature], tasks: &[WorkTask]) -> String {
    let own: Vec<&Feature> = features
        .iter()
        .filter(|feature| message.feature_ids.contains(&feature.id))
        .collect();
    let mut parts = vec![message.text.clone()];
    for feature in &own {
        let mark = match feature.state {
            FeatureState::Queued | FeatureState::Active => "⏳",
            FeatureState::Passed | FeatureState::Released | FeatureState::Shipped => "✅",
            FeatureState::Parked => "✋",
            FeatureState::Cancelled => "✖️",
        };
        let title = if own.len() > 1 {
            format!("{}: ", feature.title)
        } else {
            String::new()
        };
        let mut lines = Vec::new();
        if !feature.plan_line.is_empty() {
            lines.push(shorten(&feature.plan_line, PLAN_LENGTH));
        }
        lines.push(format!(
            "{mark} {title}{}",
            shorten(&describe_progress(feature, tasks), PROGRESS_LENGTH)
        ));
        parts.push(lines.join("\n"));
    }

    hide_secrets(&parts.join("\n\n"))
        .chars()
        .take(PROGRESS_MESSAGE_LENGTH)
        .collect()
}
