use std::path::PathBuf;
use std::process::Stdio;

use tokio::process::Command;

use super::program_error::ProgramError;

/// Runs a program of this machine with the office's own environment and nothing to read, so one that
/// would ask a question fails instead of waiting for an answer nobody gives.
pub async fn run_program(program: &'static str, args: Vec<String>, directory: PathBuf) -> Result<String, ProgramError> {
    let command = format!("{program} {}", args.join(" "));
    let output = Command::new(program)
        .args(&args)
        .current_dir(&directory)
        .stdin(Stdio::null())
        .kill_on_drop(true)
        .output()
        .await
        .map_err(|source| ProgramError::Start {
            command: command.clone(),
            source,
        })?;
    if !output.status.success() {
        let printed = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        let output = if printed.is_empty() {
            output.status.to_string()
        } else {
            printed
        };
        return Err(ProgramError::Failed { command, output });
    }

    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

#[cfg(test)]
mod tests {
    use super::run_program;

    #[tokio::test]
    async fn answers_what_the_program_printed() {
        let directory = tempfile::tempdir().unwrap();

        let version = run_program("git", vec!["--version".to_owned()], directory.path().to_path_buf())
            .await
            .unwrap();

        assert!(version.starts_with("git version"), "{version}");
    }

    #[tokio::test]
    async fn refuses_a_failed_run_with_what_it_printed_on_error() {
        let directory = tempfile::tempdir().unwrap();

        let error = run_program(
            "git",
            vec!["no-such-command".to_owned()],
            directory.path().to_path_buf(),
        )
        .await
        .unwrap_err();

        assert!(
            error.to_string().starts_with("git no-such-command failed: git: "),
            "{error}"
        );
    }

    #[tokio::test]
    async fn says_when_the_program_is_not_on_this_machine() {
        let directory = tempfile::tempdir().unwrap();

        let error = run_program("agent-office-no-such-program", vec![], directory.path().to_path_buf())
            .await
            .unwrap_err();

        assert!(error.to_string().contains("couldn't be run"), "{error}");
    }
}
