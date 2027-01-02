use std::collections::BTreeMap;
use std::path::Path;

use crate::settings::environment::Environment;

/// The agents' environment with the project's own variables, and the package managers' caches in the
/// office's own folder: the sandbox keeps an agent out of the owner's, and a cache kept between steps
/// saves the downloads. Node is told to use the sandbox's proxy, which its own requests pass by
/// otherwise. Nx works without its helper processes: they talk over sockets, which the sandbox refuses,
/// and Nx then stops when the clone's path is too long for one. What an agent learns goes into the project brain,
/// so Claude Code's own memory stays off.
pub fn build_step_environment(
    environment: &Environment,
    project: &BTreeMap<String, String>,
    caches: &Path,
) -> Environment {
    let mut environment = environment.clone();
    for (variable, value) in project {
        environment.insert(variable.clone(), value.clone());
    }
    for (variable, folder) in [
        ("npm_config_cache", "npm"),
        ("npm_config_userconfig", "npmrc"),
        ("npm_config_store_dir", "pnpm"),
        ("YARN_GLOBAL_FOLDER", "yarn"),
        ("YARN_CACHE_FOLDER", "yarn-cache"),
        ("PIP_CACHE_DIR", "pip"),
        ("GOMODCACHE", "go"),
        ("CARGO_HOME", "cargo"),
    ] {
        environment.insert(variable.to_owned(), caches.join(folder).to_string_lossy().into_owned());
    }
    for (variable, value) in [
        ("CLAUDE_CODE_DISABLE_AUTO_MEMORY", "1"),
        ("MOBILEMCP_DISABLE_TELEMETRY", "1"),
        ("DO_NOT_TRACK", "1"),
        ("NODE_USE_ENV_PROXY", "1"),
        ("NX_DAEMON", "false"),
        ("NX_ISOLATE_PLUGINS", "false"),
    ] {
        environment.insert(variable.to_owned(), value.to_owned());
    }

    environment
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::path::Path;

    use super::build_step_environment;
    use crate::settings::environment::Environment;

    #[test]
    fn adds_the_projects_variables_but_keeps_the_offices_own() {
        let project = BTreeMap::from([
            ("API_URL".to_owned(), "http://localhost:4000".to_owned()),
            ("YARN_CACHE_FOLDER".to_owned(), "/elsewhere".to_owned()),
        ]);

        let environment = build_step_environment(&Environment::new(), &project, Path::new("/caches"));

        assert_eq!(environment.get("API_URL").unwrap(), "http://localhost:4000");
        assert_eq!(environment.get("YARN_CACHE_FOLDER").unwrap(), "/caches/yarn-cache");
        assert_eq!(environment.get("CARGO_HOME").unwrap(), "/caches/cargo");
        assert_eq!(environment.get("NODE_USE_ENV_PROXY").unwrap(), "1");
        assert_eq!(environment.get("NX_ISOLATE_PLUGINS").unwrap(), "false");
    }
}
