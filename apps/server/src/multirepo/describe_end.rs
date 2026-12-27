use super::multirepo_error::MultirepoError;

/// How a change that was put back ended: a person who stopped it isn't told that it failed.
pub fn describe_end(cause: &MultirepoError) -> String {
    match cause {
        MultirepoError::Interrupted => "You stopped it.".to_owned(),
        cause => format!("That failed: {cause}"),
    }
}
