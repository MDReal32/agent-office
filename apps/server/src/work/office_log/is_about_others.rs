use std::collections::HashSet;

use super::log_entry::LogEntry;

const NUMBERED: [&str; 3] = ["task_id=", "feature=", "idea="];

/// Whether an entry names one of the `others`, or a task, feature or idea that isn't among the `own`
/// numbers, each written as in the log, such as `task_id=3`.
pub fn is_about_others(entry: &LogEntry, others: &HashSet<String>, own: &HashSet<String>) -> bool {
    let has_others_number = entry.text.split_whitespace().any(|word| {
        NUMBERED.iter().any(|kind| word.starts_with(kind)) && !own.contains(word.trim_end_matches([',', '.', ')']))
    });

    has_others_number || names_one_of(&entry.text, others)
}

fn names_one_of(text: &str, names: &HashSet<String>) -> bool {
    let is_part_of_a_name = |letter: char| letter.is_alphanumeric() || matches!(letter, '-' | '_' | '.');

    text.to_lowercase()
        .split(|letter| !is_part_of_a_name(letter))
        .any(|word| {
            names.contains(word.trim_end_matches('.'))
                || names.iter().any(|name| {
                    word.strip_prefix(name.as_str())
                        .is_some_and(|rest| rest.starts_with('.'))
                })
        })
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::is_about_others;
    use crate::work::office_log::log_entry::LogEntry;

    fn is_hidden(text: &str) -> bool {
        let entry = LogEntry {
            time: String::new(),
            level: "WARN".to_owned(),
            text: text.to_owned(),
        };
        let others = HashSet::from(["blog".to_owned()]);

        is_about_others(&entry, &others, &HashSet::from(["task_id=3".to_owned()]))
    }

    #[test]
    fn hides_what_names_another_project_or_its_tasks() {
        for text in [
            "a project can't be prepared yet project=\"Blog\"",
            "the clone failed error=/home/repos/blog/.git: no space",
            "a repository can't be connected repository=\"example-org/blog.git\"",
            "an agent of blog. broke off",
            "a step of the office's work didn't end well task_id=4 error=no",
            "an idea can't be kept idea=1",
        ] {
            assert!(is_hidden(text), "{text}");
        }
    }

    #[test]
    fn shows_what_is_about_the_office_or_the_agents_own_project() {
        for text in [
            "request failed error=no name left",
            "a step of the office's work didn't end well task_id=3 error=no",
            "a file can't be read error=/work/.blog/caches, weblog and blog-engine",
        ] {
            assert!(!is_hidden(text), "{text}");
        }
    }
}
