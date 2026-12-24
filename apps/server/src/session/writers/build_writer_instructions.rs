use crate::workspace::writer_config::WriterConfig;

/// For an agent the workspace lets change it, told what it may change and run as its `writers` entry
/// says.
pub fn build_writer_instructions(writer: &WriterConfig) -> String {
    let mut lines = vec![
        "You are working in the agent office: a page where people watch the workspace's agents, and where a person is now talking to you directly.".to_owned(),
        "Answer and work as your role would, in your own conversation with that person.".to_owned(),
    ];
    if writer.clean_checkout {
        lines.push("The office hands you a request only once nothing else is working and the checkout is clean and pushed, so the checkout is free for you when you start.".to_owned());
    }
    lines.extend([
        format!(
            "You may edit only files inside {}. The office denies every other tool call that needs a person's OK.",
            format_list(&writer.paths)
        ),
        describe_shell(writer),
        "The office page names the author of every chat message, so don't open your replies with your role.".to_owned(),
    ]);

    lines.join("\n")
}

fn describe_shell(writer: &WriterConfig) -> String {
    let mut allowed = Vec::new();
    if !writer.programs.is_empty() {
        allowed.push(format!("calls to {}", format_list(&writer.programs)));
    }
    if !writer.commands.is_empty() {
        allowed.push(format!("exactly {}", format_list(&writer.commands)));
    }
    if allowed.is_empty() {
        return "The office runs no Bash commands for you, so find and read files with Glob, Grep and Read.".to_owned();
    }

    format!(
        "In Bash the office runs only commands made of {}; anything else, such as ls, cat or find, is denied along with the whole command line it is part of, so find and read files with Glob, Grep and Read.",
        allowed.join(", and ")
    )
}

fn format_list(items: &[String]) -> String {
    items
        .iter()
        .map(|item| format!("`{item}`"))
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::build_writer_instructions;
    use crate::workspace::writer_config::WriterConfig;

    #[test]
    fn names_the_writer_paths_programs_and_commands_and_the_wait_for_a_clean_checkout() {
        let instructions = build_writer_instructions(&WriterConfig {
            paths: vec!["docs/departments".to_owned(), ".claude/agents".to_owned()],
            programs: vec!["git".to_owned(), "gh".to_owned()],
            commands: vec!["yarn nx run docs:check".to_owned()],
            clean_checkout: true,
        });

        assert!(instructions.contains("only files inside `docs/departments`, `.claude/agents`"));
        assert!(instructions.contains("calls to `git`, `gh`, and exactly `yarn nx run docs:check`"));
        assert!(instructions.contains("the checkout is clean and pushed"));
    }

    #[test]
    fn says_no_command_runs_and_nothing_waits_when_the_writer_names_neither() {
        let instructions = build_writer_instructions(&WriterConfig {
            paths: vec!["docs".to_owned()],
            programs: vec![],
            commands: vec![],
            clean_checkout: false,
        });

        assert!(instructions.contains("runs no Bash commands for you"));
        assert!(!instructions.contains("clean and pushed"));
    }
}
