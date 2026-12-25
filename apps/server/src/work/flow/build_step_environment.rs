use std::path::Path;

use crate::settings::environment::Environment;

/// The agents' environment with the package managers' caches in the office's own folder: the sandbox
/// keeps an agent out of the owner's, and a cache kept between steps saves the downloads.
pub fn build_step_environment(environment: &Environment, caches: &Path) -> Environment {
    let mut environment = environment.clone();
    for (variable, folder) in [
        ("npm_config_cache", "npm"),
        ("npm_config_userconfig", "npmrc"),
        ("npm_config_store_dir", "pnpm"),
        ("YARN_GLOBAL_FOLDER", "yarn"),
        ("YARN_CACHE_FOLDER", "yarn-cache"),
        ("PIP_CACHE_DIR", "pip"),
        ("GOMODCACHE", "go"),
    ] {
        environment.insert(variable.to_owned(), caches.join(folder).to_string_lossy().into_owned());
    }
    for (variable, value) in [("MOBILEMCP_DISABLE_TELEMETRY", "1"), ("DO_NOT_TRACK", "1")] {
        environment.insert(variable.to_owned(), value.to_owned());
    }

    environment
}
