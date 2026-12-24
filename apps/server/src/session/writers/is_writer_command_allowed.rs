use super::constants::SHELL_FORBIDDEN_TEXT;
use super::strip_heredoc_bodies::strip_heredoc_bodies;
use crate::workspace::writer_config::WriterConfig;

/// Whether a shell command is only calls to the writer's programs and its exact commands, chained with
/// `&&`, `||`, `;`, `|` or new lines: no command substitution, no redirection and no background job. A
/// heredoc's text is not read as commands, since it is only fed to one.
pub fn is_writer_command_allowed(writer: &WriterConfig, command: &str) -> bool {
    let Some(text) = strip_heredoc_bodies(command) else {
        return false;
    };
    let chained = text.replace("&&", "\n");
    if SHELL_FORBIDDEN_TEXT.iter().any(|forbidden| chained.contains(forbidden)) {
        return false;
    }

    chained
        .split([';', '|', '\n', '\r'])
        .map(str::trim)
        .filter(|segment| !segment.is_empty())
        .all(|segment| is_segment_allowed(writer, segment))
}

fn is_segment_allowed(writer: &WriterConfig, segment: &str) -> bool {
    writer.commands.iter().any(|command| command == segment)
        || writer.programs.iter().any(|program| {
            segment
                .strip_prefix(program.as_str())
                .is_some_and(|arguments| arguments.is_empty() || arguments.starts_with(' '))
        })
}

#[cfg(test)]
mod tests {
    use super::is_writer_command_allowed;
    use crate::workspace::writer_config::WriterConfig;

    fn writer(programs: &[&str], commands: &[&str]) -> WriterConfig {
        WriterConfig {
            paths: vec![],
            programs: programs.iter().map(|&program| program.to_owned()).collect(),
            commands: commands.iter().map(|&command| command.to_owned()).collect(),
            clean_checkout: false,
        }
    }

    #[test]
    fn allows_the_writer_programs_and_its_exact_commands_chained() {
        for command in [
            "git status",
            "git fetch origin develop",
            "git switch --no-track -c docs/departments/x origin/develop^0",
            "gh pr create --base develop --assignee @me",
            "yarn nx run docs:check",
            "git add -A && git commit -m 'docs: x' && git push -u origin docs/departments/x",
            "git status; git diff --cached",
            "git diff | git apply --check",
            "git status || gh pr list",
            "git status\ngit diff",
            "git status && ",
            "git commit -m 'feat(docs): x' -m \"fix(docs): y\"",
            "git commit -F - <<'EOF'\ndocs: x $(not run) `nor this` > nor that\nEOF",
            "gh pr create --body-file - <<EOF\nbody\nEOF\ngit status",
        ] {
            assert!(
                is_writer_command_allowed(&writer(&["git", "gh"], &["yarn nx run docs:check"]), command),
                "{command}"
            );
        }
    }

    #[test]
    fn denies_every_other_command() {
        for command in [
            "rm -rf docs",
            "cat file",
            "git status && rm -rf docs",
            "git status; rm -rf docs",
            "git status | sh",
            "git status\nrm file",
            "echo $(git status)",
            "git commit -m \"$(cat file)\"",
            "git log `whoami`",
            "git status > out.txt",
            "git show HEAD:a >> out.txt",
            "git apply < patch.diff",
            "git status & rm file",
            "gitx status",
            "yarnpkg add x",
            "yarn",
            "yarn exec rm -rf docs",
            "yarn node -e 1",
            "yarn dlx some-package",
            "yarn nx run docs:check --skip-nx-cache",
            "git status && yarn add x",
            "cat <<<word",
            "git commit -F - <<'EOF'\nbody\nEOF\nrm file",
            "git commit -F - <<EOF\n$(rm -rf docs)\nEOF",
            "git commit -m \"<<EOF\"\nrm -rf docs\nEOF",
            "git status # <<EOF\nrm -rf docs\nEOF",
            "git commit -F - <<EOF.x\nbody\nEOF.x\nrm -rf docs\nEOF",
            "git commit -F - <<'EOF'\r\nEOF\r\nrm -rf docs\nEOF",
            "git log \\ #'\ngit log <<EOF\n'; rm -rf docs #\nEOF",
            "git log \\$'\\'' <<EOF\n'; rm -rf docs #\nEOF",
            "git log =(rm -rf docs)",
            "git add *(e:'rm -rf docs':)",
            "(git status)",
        ] {
            assert!(
                !is_writer_command_allowed(&writer(&["git", "gh"], &["yarn nx run docs:check"]), command),
                "{command}"
            );
        }
    }

    #[test]
    fn allows_nothing_to_a_writer_without_programs_or_commands() {
        assert!(!is_writer_command_allowed(&writer(&[], &[]), "git status"));
    }
}
