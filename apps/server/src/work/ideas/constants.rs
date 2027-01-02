/// What a comment of the owner's is answered with when no answer comes about.
pub const NO_ANSWER: &str = "I read this, but I can't come up with a good answer right now, sorry. Write it again later and I'll have another go.";

/// How often the office tries what a verdict asks of it, and an answer to a comment, before it goes on
/// without.
pub const IDEA_TRIES: u32 = 3;

/// How many seconds lie before the next try, times the tries so far.
pub const IDEA_RETRY: i64 = 60;

pub const TITLE_LIMIT: usize = 100;

/// How many ideas the coordinator is told of, the newest ones.
pub const LISTED_IDEAS: usize = 100;

pub const LISTED_TEXT_LENGTH: usize = 200;

/// Words that say nothing about what an idea is.
pub const EMPTY_WORDS: [&str; 14] = [
    "the", "and", "for", "with", "from", "into", "that", "this", "add", "new", "make", "let", "show", "our",
];

/// Which share of the shorter title's words must be in the other one for two ideas to be alike.
pub const ALIKE_TITLES: f64 = 0.6;

/// Which share of all words two texts must have in common to be alike.
pub const ALIKE_TEXTS: f64 = 0.5;
