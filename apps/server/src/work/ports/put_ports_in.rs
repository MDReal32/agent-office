use super::constants::PORTS_PER_STEP;
use crate::workspace::project_config::ProjectConfig;

/// A project's settings with a step's own ports where they say `{port}`, or `{port+1}` to `{port+9}`
/// for an app that is more than one server.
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
        app.start = put(&app.start);
        app.url = app.url.as_deref().map(put);
    }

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
    }
}
