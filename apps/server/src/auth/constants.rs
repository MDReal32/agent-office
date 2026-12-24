pub const ACCESS_TOKEN_BYTES: usize = 32;

pub const ACCESS_TOKEN_TTL_MS: i64 = 12 * 60 * 60 * 1000;

pub const GITHUB_SIGN_IN_SECRET_BYTES: usize = 32;

/// A started sign-in's state works once, and for this long.
pub const GITHUB_SIGN_IN_TTL_MS: i64 = 10 * 60 * 1000;

/// How many started sign-ins the office remembers at once; one more lets go of the oldest.
pub const MAX_PENDING_GITHUB_SIGN_INS: usize = 100;

/// A founder's desk is named after their GitHub login, `FOUNDER_DESK_PREFIX` in `@agent-office/api`.
pub const FOUNDER_DESK_PREFIX: &str = "founder-";
