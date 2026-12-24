use std::time::Duration;

/// How often the office looks whether a hire's pull request was merged and pulled, or closed.
pub const HIRE_CHECK_INTERVAL: Duration = Duration::from_mins(1);

pub const HIRE_DESCRIPTION_TIMEOUT: Duration = Duration::from_mins(3);

pub const HIRE_DESCRIPTION_MAX_TURNS: u32 = 30;

pub const HIRE_DESCRIPTION_MODEL: &str = "sonnet";

pub const HIRE_DESCRIPTION_TOOLS: [&str; 3] = ["Read", "Grep", "Glob"];

pub const BRANCH_NAME_MAX_LENGTH: usize = 120;

pub const BRANCH_NAME_PATTERN: &str = "^[a-z0-9][a-z0-9._/-]*$";

pub const PULL_REQUEST_TITLE_MAX_LENGTH: usize = 200;

pub const CLOSED_PULL_REQUEST: &str = "CLOSED";

pub const HIRE_WORKTREE_PREFIX: &str = "agent-office-hire-";

pub const REMOTE: &str = "origin";

pub const REMOTE_HEAD: &str = "refs/remotes/origin/HEAD";

pub const HIRE_DESCRIPTION_TASK: &str = "The founders just saved a new agent in the office's editor. The office commits it on a new branch of the workspace's repository, pushes it and opens a pull request into the default branch, and you write the words for that.
Read the workspace's CLAUDE.md and its rules on branches, commits and pull requests first, and follow them exactly: the branch name's form, the commit message's form and trailers, and what a pull request's description holds.
branch: a new branch name, never the default branch.
commitMessage: the whole commit message.
title and body: the pull request's title and description, in Markdown.
announcement: one or two sentences to the founders in the office chat, in your own voice, saying who you are hiring and what to check in the pull request. The office adds the pull request's link after it.
Answer only in the structured output asked for. Don't change any file.";
