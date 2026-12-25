/// What a bot may do in a server, as Discord counts it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Permission {
    pub bit: u64,
    pub name: &'static str,
}
