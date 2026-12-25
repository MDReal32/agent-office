use indexmap::IndexMap;

use super::command_word::CommandWord;
use super::constants::{COMMAND_PHRASES, FILLER_WORDS, RULE_MARKS, RULE_STARTS};
use super::owner_command::OwnerCommand;
use super::queue_place::QueuePlace;
use super::split_project::split_project;
use crate::workspace::project_config::ProjectConfig;

/// What a message asks for when that is plain without a model, or None when it isn't.
pub fn read_command(text: &str, projects: &IndexMap<String, ProjectConfig>) -> Option<OwnerCommand> {
    let text = text.trim();
    let (project, text) = match split_project(text, projects) {
        Some((project, rest)) => (Some(project), rest),
        None => (None, text),
    };
    if let Some(command) = read_phrase(text) {
        return Some(command);
    }
    if let Some(rule) = read_rule(text) {
        return Some(OwnerCommand::Rule { project, text: rule });
    }
    if project.is_none() || text.is_empty() || text.ends_with('?') {
        return None;
    }

    Some(OwnerCommand::NewTask {
        project,
        text: text.to_owned(),
    })
}

fn read_phrase(text: &str) -> Option<OwnerCommand> {
    let lowercase = text.to_lowercase().replace('\u{307}', "").replace('’', "'");
    let mut id = None;
    let mut words = Vec::new();
    for word in lowercase.split_whitespace() {
        let word = word.trim_matches(|letter: char| !letter.is_alphanumeric() && letter != '#');
        if let Some(number) = word
            .strip_prefix('#')
            .unwrap_or(word)
            .parse::<i64>()
            .ok()
            .filter(|_| id.is_none())
        {
            id = Some(number);
        } else if !word.is_empty() && !FILLER_WORDS.contains(&word) {
            words.push(word);
        }
    }
    let phrase = words.join(" ");
    let (word, _) = COMMAND_PHRASES
        .iter()
        .find(|(_, phrases)| phrases.contains(&phrase.as_str()))?;

    Some(match word {
        CommandWord::Status => OwnerCommand::Status,
        CommandWord::Details => OwnerCommand::Details,
        CommandWord::Pause => OwnerCommand::Pause(id),
        CommandWord::Resume => OwnerCommand::Resume(id),
        CommandWord::Cancel => OwnerCommand::Cancel(id),
        CommandWord::First => place(id, QueuePlace::First),
        CommandWord::Usual => place(id, QueuePlace::Usual),
        CommandWord::Last => place(id, QueuePlace::Last),
    })
}

fn place(id: Option<i64>, place: QueuePlace) -> OwnerCommand {
    OwnerCommand::Place { id, place }
}

fn read_rule(text: &str) -> Option<String> {
    let lowercase = text.to_lowercase();
    let marked = RULE_MARKS
        .iter()
        .find(|mark| lowercase.starts_with(**mark))
        .map(|mark| text.chars().skip(mark.chars().count()).collect::<String>());
    let rule = marked.or_else(|| {
        RULE_STARTS
            .iter()
            .any(|start| lowercase.starts_with(&format!("{start} ")))
            .then(|| text.to_owned())
    })?;

    Some(rule.trim().to_owned()).filter(|rule| !rule.is_empty())
}

#[cfg(test)]
mod tests {
    use indexmap::IndexMap;

    use super::read_command;
    use crate::work::messages::owner_command::OwnerCommand;
    use crate::work::messages::queue_place::QueuePlace;
    use crate::workspace::project_config::ProjectConfig;

    fn read(text: &str) -> Option<OwnerCommand> {
        let shop = ProjectConfig {
            also_called: vec!["The Shop".to_owned()],
            ..ProjectConfig::default()
        };

        read_command(text, &IndexMap::from([("shop".to_owned(), shop)]))
    }

    fn shop() -> Option<String> {
        Some("shop".to_owned())
    }

    #[test]
    fn takes_a_task_for_the_project_it_names() {
        for text in [
            "Shop: add a wish list",
            "the shop - add a wish list",
            "SHOP:add a wish list",
        ] {
            assert_eq!(
                read(text),
                Some(OwnerCommand::NewTask {
                    project: shop(),
                    text: "add a wish list".to_owned()
                }),
                "{text}"
            );
        }
    }

    #[test]
    fn knows_the_short_commands_in_three_languages() {
        for (text, command) in [
            ("Status?", OwnerCommand::Status),
            ("shop: status", OwnerCommand::Status),
            ("Vəziyyət necədir?", OwnerCommand::Status),
            ("/pause", OwnerCommand::Pause(None)),
            ("стоп!", OwnerCommand::Pause(None)),
            ("please pause task #4", OwnerCommand::Pause(Some(4))),
            ("Davam et", OwnerCommand::Resume(None)),
            ("resume #3", OwnerCommand::Resume(Some(3))),
            ("отмени задачу 12", OwnerCommand::Cancel(Some(12))),
            (
                "#3 first",
                OwnerCommand::Place {
                    id: Some(3),
                    place: QueuePlace::First,
                },
            ),
        ] {
            assert_eq!(read(text), Some(command), "{text}");
        }
    }

    #[test]
    fn takes_a_correction_as_a_rule() {
        for (text, project, rule) in [
            ("shop: Never use a purple button", shop(), "Never use a purple button"),
            ("Remember: prices come with tax", None, "prices come with tax"),
            ("Никогда не меняй логотип", None, "Никогда не меняй логотип"),
        ] {
            assert_eq!(
                read(text),
                Some(OwnerCommand::Rule {
                    project,
                    text: rule.to_owned()
                }),
                "{text}"
            );
        }
    }

    #[test]
    fn leaves_the_rest_to_a_model() {
        for text in [
            "add a wish list to the shop",
            "shop: how far is the wish list?",
            "stop using purple buttons",
            "bank: add cards",
            "",
        ] {
            assert_eq!(read(text), None, "{text}");
        }
    }
}
