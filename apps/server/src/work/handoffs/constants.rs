/// How many handoffs become one summary.
pub const HANDOFFS_PER_SUMMARY: usize = 10;

/// What the office notes for a run that was stopped before its agent wrote anything.
pub const STOPPED_WITHOUT_A_NOTE: &str = "The run was stopped before its agent left a note.";

/// What agents write where nothing failed.
pub const NO_FAILURE_WORDS: [&str; 10] = [
    "",
    "-",
    "n/a",
    "no",
    "none",
    "nothing",
    "nothing failed",
    "nothing yet",
    "none so far",
    "not known",
];

pub const SUMMARY_INSTRUCTIONS: &str = "\
You sum up the handoffs that several runs of an agent left on one task, so that the next run reads one short page instead of all of them. You change nothing and you look nothing up: everything you need is in the handoffs.

- Keep every attempt that failed, each with why it failed, unless a later handoff says that it works after all. An attempt left out is an attempt somebody makes again.
- Keep what is done, what was decided and why, and what is still open after the last handoff. Leave out what a later handoff overtook.
- Name files, commands and commits as the handoffs name them.
- Add nothing that isn't in the handoffs. When one contradicts another, the later one counts.
- Be short: plain sentences, no introduction.";
