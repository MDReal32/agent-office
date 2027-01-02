/// What a writer says when its request waits: that it will start once the office is free, and what it
/// is waiting for now.
pub fn describe_writer_wait(reasons: &[String]) -> String {
    format!(
        "I will start once nothing else is working and the checkout is clean and pushed. Waiting for: {}.",
        reasons.join("; ")
    )
}
