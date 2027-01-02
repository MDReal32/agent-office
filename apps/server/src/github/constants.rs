use std::time::Duration;

pub const GITHUB_COM_HOST: &str = "github.com";

pub const GITHUB_COM_API_URL: &str = "https://api.github.com";

/// A GitHub Enterprise Server serves its REST API under this path of its own host, while github.com
/// serves it from a host of its own.
pub const ENTERPRISE_API_PATH: &str = "/api/v3";

pub const GITHUB_AUTHORIZE_PATH: &str = "/login/oauth/authorize";

pub const GITHUB_ACCESS_TOKEN_PATH: &str = "/login/oauth/access_token";

/// The page's route GitHub sends people back to after sign-in, `GITHUB_CALLBACK_PATH` in
/// `@agent-office/api`.
pub const GITHUB_CALLBACK_PATH: &str = "/ooauth2/callback/github";

pub const GITHUB_API_VERSION: &str = "2022-11-28";

pub const GITHUB_USER_AGENT: &str = "agent-office";

/// A slow or unreachable GitHub fails the sign-in this quickly instead of holding the request open.
pub const GITHUB_REQUEST_TIMEOUT: Duration = Duration::from_secs(5);

pub const ACTIVE_MEMBERSHIP_STATE: &str = "active";
