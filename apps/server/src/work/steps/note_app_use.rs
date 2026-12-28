use serde_json::{Value, json};

use super::step_host::StepHost;

/// Adds to a report what the office saw of the agent and the app, whatever the agent says.
pub fn note_app_use(report: &mut Value, host: &StepHost) {
    if let Some(fields) = report.as_object_mut() {
        fields.insert("used_the_app".to_owned(), json!(host.has_used_the_app()));
        fields.insert("opened_the_app".to_owned(), json!(host.has_opened_the_app()));
    }
}
