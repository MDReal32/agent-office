/// The MCP server that gives the coordinator who talks with the owner the office itself.
pub const HOME_SERVER: &str = "office-home";

pub const CONNECT_REPOSITORY: &str = "connect_repository";

/// How many similar repositories are named when none has the name the owner gave.
pub const SIMILAR_REPOSITORIES: usize = 8;

pub const ONLY_THE_OWNER_CONNECTS: &str =
    "Only the owner connects a repository, and somebody else wrote to you last. Nothing was changed.";

/// Has git give up on a clone that brings nothing for this long, such as after the machine slept.
pub const GIVE_UP_ON_SILENCE: [&str; 4] = ["-c", "http.lowSpeedLimit=1", "-c", "http.lowSpeedTime=60"];

/// One repository a line, as `GithubRepository` reads it.
pub const REPOSITORY_FIELDS: &str = ".[] | {full_name, description, private, archived, default_branch, pushed_at, html_url, can_push: .permissions.push} | tojson";
