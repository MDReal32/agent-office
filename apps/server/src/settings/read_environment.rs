use super::environment::Environment;

/// This process's environment. A variable that isn't text can't be a setting, so it is left out.
pub fn read_environment() -> Environment {
    std::env::vars_os()
        .filter_map(|(name, value)| Some((name.into_string().ok()?, value.into_string().ok()?)))
        .collect()
}
