/// The forum the ideas' posts are in. Another one starts without posts.
pub const IDEAS_FORUM: &str = "discord-ideas-forum";

pub const APPROVE: &str = "👍";
pub const REJECT: &str = "👎";

/// After how many seconds the office looks again whether every open idea can still be decided on.
pub const REVIEW_EVERY: i64 = 60 * 60;

/// How many tags Discord lets a post have.
pub const TAG_LIMIT: usize = 5;

/// How many seconds before its time a post may be put away and still count as put away by Discord.
pub const REST_MARGIN: i64 = 60 * 60;
