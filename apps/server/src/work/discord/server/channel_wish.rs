/// A channel the office needs, and the id it had before.
#[derive(Debug, Clone, Copy)]
pub struct ChannelWish<'a> {
    pub kind: u64,
    pub name: &'a str,
    pub topic: &'a str,
    pub known_id: Option<&'a str>,
    /// The channels of its kind that are something else's, whatever their names are.
    pub taken: &'a [String],
}
