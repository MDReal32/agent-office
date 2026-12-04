/// The program that opens an address in the default browser, and its arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrowserCommand {
    pub command: &'static str,
    pub args: Vec<String>,
}
