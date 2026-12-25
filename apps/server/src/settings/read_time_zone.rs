/// The IANA time zone the computer is set to, such as `Asia/Baku`, None when it can't be told.
pub fn read_time_zone() -> Option<String> {
    match iana_time_zone::get_timezone() {
        Ok(time_zone) => Some(time_zone),
        Err(error) => {
            tracing::warn!(%error, "the computer's time zone can't be read, so the company's country stays unknown");
            None
        }
    }
}
