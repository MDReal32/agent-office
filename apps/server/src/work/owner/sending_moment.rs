/// What decides which notes may go out now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SendingMoment {
    pub now: i64,
    pub is_quiet_time: bool,
    /// Whether the owner is still writing or an answer to them is still under way.
    pub is_talking: bool,
    /// When news last went out.
    pub last_news: Option<i64>,
    /// How many seconds lie between two bundles of news.
    pub news_wait: i64,
}
