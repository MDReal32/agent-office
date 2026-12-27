/// Tells an agent that a tool call needs a person's OK and nobody is there. For a command it says why,
/// and that others run: an agent that hears only a refusal takes it that no command does.
pub fn refuse_tool(tool: &str, reason: Option<&str>) -> String {
    if tool != "Bash" {
        return format!(
            "{tool} isn't available in the office's unattended work. Nobody is there to allow it, so find another way inside your folder, or end with `stuck` and say what is missing."
        );
    }
    let why = reason
        .map(str::trim)
        .filter(|reason| !reason.is_empty())
        .map(|reason| format!(": {}", reason.trim_end_matches('.')))
        .unwrap_or_default();

    format!(
        "Only this one command was refused, because it needs a person's OK and nobody is there{why}. Other commands run. Say the same in simple commands, one at a time, with paths written out instead of variables, without a `NAME=value` in front, and without a `( … )` group or a loop. Write files with the Write tool, and start a server as a command of its own with `run_in_background`."
    )
}

#[cfg(test)]
mod tests {
    use super::refuse_tool;

    #[test]
    fn says_why_a_command_was_refused_and_that_others_run() {
        let refusal = refuse_tool("Bash", Some("A variable can't be checked before it runs."));

        assert!(refusal.contains("nobody is there: A variable can't be checked before it runs. Other commands run."));
        assert!(!refusal.contains("isn't available"));
        assert!(refuse_tool("Bash", None).contains("nobody is there. Other commands run."));
        assert!(refuse_tool("NotebookEdit", None).starts_with("NotebookEdit isn't available"));
    }
}
