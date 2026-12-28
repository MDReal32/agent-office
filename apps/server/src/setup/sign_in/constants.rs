/// Where setup's link starts the sign-in, before the link's secret.
pub const SIGN_IN_PATH: &str = "/setup";

/// Enough that nobody guesses the link, and still short enough for one line of a terminal.
pub const LINK_SECRET_BYTES: usize = 16;
