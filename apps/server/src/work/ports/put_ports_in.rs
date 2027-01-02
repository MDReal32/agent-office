use super::constants::{PORT_VARIABLE, PORTS_PER_STEP};
use super::split_variables::split_variables;
use crate::workspace::project_config::ProjectConfig;

/// A project's settings with a step's own ports where they say `{port}`, or `{port+1}` to `{port+9}`
/// for an app that is more than one server. `PORT`, which most servers and tests listen to, is the first
/// of them unless the project sets it, and what the start command sets is set for every command.
pub fn put_ports_in(config: &ProjectConfig, first: u16) -> ProjectConfig {
    let put = |text: &str| {
        (1..PORTS_PER_STEP).fold(text.replace("{port}", &first.to_string()), |text, step| {
            text.replace(&format!("{{port+{step}}}"), &(first + step).to_string())
        })
    };
    let mut config = config.clone();
    for value in config.environment.values_mut() {
        *value = put(value);
    }
    if let Some(app) = &mut config.app {
        let start = put(&app.start);
        let (variables, command) = split_variables(&start);
        command.clone_into(&mut app.start);
        config.environment.extend(variables);
        app.url = app.url.as_deref().map(put);
    }
    config
        .environment
        .entry(PORT_VARIABLE.to_owned())
        .or_insert_with(|| first.to_string());

    config
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::put_ports_in;
    use crate::workspace::app_config::AppConfig;
    use crate::workspace::project_config::ProjectConfig;

    #[test]
    fn fills_in_the_ports_of_the_step() {
        let config = ProjectConfig {
            app: Some(AppConfig {
                start: "npm start -- --port {port}".to_owned(),
                url: Some("http://localhost:{port}".to_owned()),
            }),
            environment: BTreeMap::from([("API_PORT".to_owned(), "{port+1}".to_owned())]),
            ..ProjectConfig::default()
        };

        let config = put_ports_in(&config, 20_010);

        let app = config.app.unwrap();
        assert_eq!(app.start, "npm start -- --port 20010");
        assert_eq!(app.url.unwrap(), "http://localhost:20010");
        assert_eq!(config.environment["API_PORT"], "20011");
        assert_eq!(config.environment["PORT"], "20010");
    }

    #[test]
    fn sets_what_the_start_command_sets() {
        let config = ProjectConfig {
            app: Some(AppConfig {
                start: "PORT={port+2} npm start".to_owned(),
                url: None,
            }),
            ..ProjectConfig::default()
        };

        let config = put_ports_in(&config, 20_010);

        assert_eq!(config.app.unwrap().start, "npm start");
        assert_eq!(config.environment["PORT"], "20012");
    }
}
