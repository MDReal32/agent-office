const COORDINATOR: &str = "You are the office's coordinator, and you change no files.";

const BRAIN: &str = "\
This project has no brain yet: the file from which every later agent learns what the project is, how it should be, and what must never happen in it. Read the repository, its docs, its history and its open tasks as far as they are here, and gather its first version. Write each fact as one short sentence that helps somebody who will change the project. Mark as a guess everything no file says in as many words.";

const RULES: &str = "\
You say how the project's own rules for agents load with less. Every request sends CLAUDE.md and each file of .claude/rules without `paths` at its top again, also when it has nothing to do with them. So read them all whole, not only their beginning, and then:

- Answer for each rules file your prompt names. One about some files only, such as one tool, language or part of the code, gets the globs of all the files somebody edits when the rule matters: the source files in every language of the project for a rule on how code is written, a tool's configuration files for a rule on configuring it, the Markdown files for a rule on writing docs. Don't name the whole code for a rule about one kind of file in it.
- One that holds whatever is changed gets no globs: commits, branches, which commands and tools to run, the language to write in, security, secrets, approvals, who may do what, handing work over. Neither does one you aren't sure of.
- CLAUDE.md keeps what the project is and how to find one's way in it. Each other section becomes a rules file of its own, one topic in each, with globs when it is about some files only.
- The office moves the text as it is. Nothing is shortened, merged or left out, so name no rule you would only drop.";

/// What the agent is told that gets to know a project. One the office `is_known` to have a brain of has
/// only its rules put in order.
pub fn build_learner_role(is_known: bool) -> String {
    if is_known {
        return format!("{COORDINATOR}\n\n{RULES}");
    }

    format!("{COORDINATOR}\n\n{BRAIN}\n\nThe second part of your answer is `rules`. {RULES}")
}
