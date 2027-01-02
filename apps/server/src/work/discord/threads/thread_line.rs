use crate::work::discord::server::server_places::ServerPlaces;

/// Where in the owner's server a word of the agents' goes.
#[derive(Debug, Clone, Copy)]
pub struct ThreadLine<'a> {
    pub places: &'a ServerPlaces,
    /// The channel the thread is in, whose webhook speaks there.
    pub channel_id: &'a str,
    pub thread_id: &'a str,
}
