use serde::Deserialize;

/// An agent allowed to change the workspace: the folders its file tools may write in, the programs it
/// may run with any arguments, the commands it may run exactly as written, and whether its requests
/// wait for the office to be free and the checkout clean.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WriterConfig {
    pub paths: Vec<String>,
    #[serde(default)]
    pub programs: Vec<String>,
    #[serde(default)]
    pub commands: Vec<String>,
    #[serde(default, rename = "clean-checkout")]
    pub clean_checkout: bool,
}
