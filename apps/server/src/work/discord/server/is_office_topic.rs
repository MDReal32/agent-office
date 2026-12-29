use super::constants::{GENERAL_TOPIC, IDEAS_TOPIC, PROJECT_TOPIC_END, PROJECT_TOPIC_START};

/// Whether an office wrote this topic, for its `general` channel, its `ideas` forum or a project's channel,
/// and the owner didn't change it.
pub fn is_office_topic(topic: &str) -> bool {
    let is_project_topic = topic
        .strip_prefix(PROJECT_TOPIC_START)
        .and_then(|rest| rest.strip_suffix(PROJECT_TOPIC_END))
        .is_some_and(|project| !project.is_empty());

    topic == GENERAL_TOPIC || topic == IDEAS_TOPIC || is_project_topic
}

#[cfg(test)]
mod tests {
    use super::is_office_topic;
    use crate::work::discord::server::constants::{GENERAL_TOPIC, IDEAS_TOPIC};
    use crate::work::discord::server::write_project_topic::write_project_topic;

    #[test]
    fn knows_the_topics_an_office_writes_and_no_others() {
        assert!(is_office_topic(GENERAL_TOPIC));
        assert!(is_office_topic(IDEAS_TOPIC));
        assert!(is_office_topic(&write_project_topic("another-shop")));

        assert!(!is_office_topic(""));
        assert!(!is_office_topic(&write_project_topic("")));
        assert!(!is_office_topic(&format!("{GENERAL_TOPIC} And news.")));
    }
}
