use crate::programs::program_error::ProgramError;

/// Says in one plain sentence why git couldn't bring a repository in. What git printed is for the log.
pub fn describe_clone_failure(error: &ProgramError) -> &'static str {
    let printed = error.to_string().to_lowercase();
    let has = |words: &[&str]| words.iter().any(|word| printed.contains(word));
    if has(&["operation too slow", "timed out"]) {
        return "GitHub didn't answer for a minute. Try again in a moment";
    }
    if has(&["could not resolve host", "couldn't connect", "failed to connect"]) {
        return "GitHub can't be reached. Is this machine online?";
    }
    if has(&["authentication failed", "could not read username", "not found", "403"]) {
        return "GitHub doesn't let this machine read it. Check `gh auth status` there";
    }
    if has(&["no space left"]) {
        return "this machine's disk is full";
    }

    "git couldn't download it. The office's log says why"
}

#[cfg(test)]
mod tests {
    use super::describe_clone_failure;
    use crate::programs::program_error::ProgramError;

    #[test]
    fn says_what_the_owner_can_do_and_not_what_git_was_told() {
        for (printed, said) in [
            (
                "Operation too slow. Less than 1 bytes/sec transferred the last 60 seconds",
                "GitHub didn't answer",
            ),
            ("Could not resolve host: github.com", "can't be reached"),
            ("remote: Repository not found.", "doesn't let this machine"),
            ("something else", "git couldn't download it"),
        ] {
            let error = ProgramError::Failed {
                command: "git clone".to_owned(),
                output: format!("fatal: {printed}"),
            };

            let description = describe_clone_failure(&error);

            assert!(description.contains(said), "{description}");
        }
    }
}
