pub const LOOPBACK_HOSTNAMES: [&str; 3] = ["localhost", "127.0.0.1", "[::1]"];

pub const BEARER_SCHEME: &str = "Bearer";

/// The hooks' activity route, under the API prefix, which takes the hook's key instead of a sign-in.
pub const ACTIVITY_PATH: &str = "/v1/activity";

pub const HOOK_KEY_BYTES: usize = 32;

/// The sign-in routes, under the API prefix, which take no sign-in when posted.
pub const AUTH_PATH_PREFIX: &str = "/v1/auth/";

pub const JSON_MEDIA_TYPE: &str = "application/json";
