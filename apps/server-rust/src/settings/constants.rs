use crate::github::constants::GITHUB_COM_HOST;

/// Where the office runs when setup hasn't said: it serves the page and the API there, on one port,
/// and GitHub sends people back there after sign-in.
pub const DEFAULT_OFFICE_URL: &str = "http://localhost:3500";

pub const DEFAULT_GITHUB_HOST: &str = GITHUB_COM_HOST;
