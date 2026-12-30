/// The desks of those who do the office's own work where no agent of the workspace does it, each with what
/// happens there.
pub const PART_DESKS: [(&str, &str); 3] = [
    (
        "builder",
        "Builds the tasks nobody else in the repository is right for.",
    ),
    (
        "reviewer",
        "Reads every change before it goes on, and sends back what isn't good enough.",
    ),
    ("tester", "Tries every finished feature the way a person would use it."),
];

pub const COORDINATOR_ABOUT: &str = "Talks with you, plans what you ask for and gives the work to the right agents.";

pub const MASTER_ABOUT: &str =
    "Talks with you, and passes what you ask for to the coordinator of the repository it is for.";

pub const REPOSITORY_COORDINATOR_ABOUT: &str =
    "Plans what you ask for in this repository and gives each task to the right agent.";
