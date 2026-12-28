/// How the person starting the office wants it opened.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LaunchOptions {
    pub open_browser: bool,
    /// Whether it answers at this machine's addresses in the local network too.
    pub on_network: bool,
}
