use indexmap::IndexMap;

use super::command_word::CommandWord;
use super::constants::{COMMAND_PHRASES, RULE_MARKS, RULE_STARTS};
use super::owner_command::OwnerCommand;
use super::queue_place::QueuePlace;
use super::read_words::read_words;
use super::split_project::split_project;
use super::take_project_out::take_project_out;
use super::work_target::WorkTarget;
use crate::workspace::project_config::ProjectConfig;

/// What a message asks for when that is plain without a model, or None when it isn't. `here` is the
/// project whose channel it was written in, which a command is for when it names none. A wish needs
/// the project's name even there, since anything else may be just talk. A phrase that is never about
/// one project, such as the clean of the Discord server, is read only when the message names no
/// project and no feature's number.
pub fn read_command(
    text: &str,
    projects: &IndexMap<String, ProjectConfig>,
    here: Option<&str>,
) -> Option<OwnerCommand> {
    let text = text.trim();
    let (project, text) = match split_project(text, projects) {
        Some((project, rest)) => (Some(project), rest),
        None => (None, text),
    };
    let meant = project.clone().or_else(|| here.map(str::to_owned));
    if let Some(command) = read_phrase(text, meant.as_ref(), project.is_some(), projects) {
        return Some(command);
    }
    if let Some(rule) = read_rule(text) {
        return Some(OwnerCommand::Rule {
            project: meant,
            text: rule,
        });
    }
    if project.is_none() || text.is_empty() || text.ends_with('?') {
        return None;
    }

    Some(OwnerCommand::NewTask {
        project,
        text: text.to_owned(),
    })
}

/// `is_named` says whether the message named `project` itself, in front of the phrase.
fn read_phrase(
    text: &str,
    project: Option<&String>,
    is_named: bool,
    projects: &IndexMap<String, ProjectConfig>,
) -> Option<OwnerCommand> {
    let mut words = read_words(text);
    let number = words
        .iter()
        .position(|word| word.strip_prefix('#').unwrap_or(word).parse::<i64>().is_ok());
    let id = number.and_then(|index| words.remove(index).trim_start_matches('#').parse().ok());
    let within = take_project_out(&words, projects);
    if let Some(word) = find_word(&words) {
        if word.is_for_office_alone() && (is_named || within.is_some() || id.is_some()) {
            return None;
        }
        return Some(build_command(word, project.cloned(), id));
    }
    let (project, words) = within?;

    find_word(&words)
        .filter(|word| !word.is_for_office_alone())
        .map(|word| build_command(word, Some(project), id))
}

fn find_word(words: &[String]) -> Option<CommandWord> {
    let phrase = words.join(" ");

    COMMAND_PHRASES
        .iter()
        .find(|(_, phrases)| phrases.contains(&phrase.as_str()))
        .map(|(word, _)| *word)
}

fn build_command(word: CommandWord, project: Option<String>, id: Option<i64>) -> OwnerCommand {
    let target = WorkTarget::of(project.clone(), id);
    let place = |target, place| OwnerCommand::Place { target, place };

    match word {
        CommandWord::Status => OwnerCommand::Status(project),
        CommandWord::Details => OwnerCommand::Details,
        CommandWord::Pause => OwnerCommand::Pause(target),
        CommandWord::Resume => OwnerCommand::Resume(target),
        CommandWord::Cancel => OwnerCommand::Cancel(id),
        CommandWord::First => place(target, QueuePlace::First),
        CommandWord::Usual => place(target, QueuePlace::Usual),
        CommandWord::Last => place(target, QueuePlace::Last),
        CommandWord::CleanServer => OwnerCommand::CleanServer,
    }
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
    use std::collections::HashSet;

    use indexmap::IndexMap;

    use super::read_command;
    use crate::work::messages::constants::{COMMAND_PHRASES, SERVER_PHRASES};
    use crate::work::messages::owner_command::OwnerCommand;
    use crate::work::messages::queue_place::QueuePlace;
    use crate::work::messages::work_target::WorkTarget;
    use crate::workspace::project_config::ProjectConfig;

    const CLEAN_PHRASES: [&str; 14] = [
        "clean the server",
        "clean server",
        "clean up the server",
        "clean discord",
        "clean up discord",
        "clean the discord server",
        "clean up the discord server",
        "почисти сервер",
        "очисти сервер",
        "почисти дискорд",
        "очисти дискорд",
        "serveri təmizlə",
        "server təmizlə",
        "discordu təmizlə",
    ];

    fn read(text: &str) -> Option<OwnerCommand> {
        read_in(text, None)
    }

    fn read_in(text: &str, here: Option<&str>) -> Option<OwnerCommand> {
        let shop = ProjectConfig {
            also_called: vec!["The Shop".to_owned()],
            ..ProjectConfig::default()
        };

        let projects = IndexMap::from([("shop".to_owned(), shop), ("blog".to_owned(), ProjectConfig::default())]);

        read_command(text, &projects, here)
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
            ("Status?", OwnerCommand::Status(None)),
            ("shop: status", OwnerCommand::Status(shop())),
            ("Vəziyyət necədir?", OwnerCommand::Status(None)),
            ("/pause", OwnerCommand::Pause(WorkTarget::Office)),
            ("стоп!", OwnerCommand::Pause(WorkTarget::Office)),
            ("Пауза сейчас", OwnerCommand::Pause(WorkTarget::Office)),
            ("please pause task #4", OwnerCommand::Pause(WorkTarget::Feature(4))),
            ("Davam et", OwnerCommand::Resume(WorkTarget::Office)),
            ("İndi davam et", OwnerCommand::Resume(WorkTarget::Office)),
            ("resume #3", OwnerCommand::Resume(WorkTarget::Feature(3))),
            ("отмени задачу 12", OwnerCommand::Cancel(Some(12))),
            (
                "#3 first",
                OwnerCommand::Place {
                    target: WorkTarget::Feature(3),
                    place: QueuePlace::First,
                },
            ),
        ] {
            assert_eq!(read(text), Some(command), "{text}");
        }
    }

    #[test]
    fn takes_a_command_in_a_projects_channel_for_that_project() {
        let shop = WorkTarget::Project("shop".to_owned());
        let blog = WorkTarget::Project("blog".to_owned());
        for (text, command) in [
            ("status", Some(OwnerCommand::Status(Some("shop".to_owned())))),
            ("pause", Some(OwnerCommand::Pause(shop))),
            ("pause blog", Some(OwnerCommand::Pause(blog))),
            (
                "never use red",
                Some(OwnerCommand::Rule {
                    project: Some("shop".to_owned()),
                    text: "never use red".to_owned(),
                }),
            ),
            ("add a wish list", None),
        ] {
            assert_eq!(read_in(text, Some("shop")), command, "{text}");
        }
    }

    #[test]
    fn hears_which_project_a_command_is_for() {
        let target = WorkTarget::Project("shop".to_owned());
        for (text, command) in [
            ("shop: pause", OwnerCommand::Pause(target.clone())),
            ("pause the shop", OwnerCommand::Pause(target.clone())),
            ("Shop resume!", OwnerCommand::Resume(target.clone())),
            ("shop: pause #4", OwnerCommand::Pause(WorkTarget::Feature(4))),
            (
                "please prioritize shop",
                OwnerCommand::Place {
                    target,
                    place: QueuePlace::First,
                },
            ),
        ] {
            assert_eq!(read(text), Some(command), "{text}");
        }
        assert_eq!(read("pause the bank"), None);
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
    fn knows_the_clean_of_the_server_in_three_languages() {
        for phrase in CLEAN_PHRASES {
            for text in [
                phrase.to_owned(),
                phrase.to_uppercase(),
                format!("Please {phrase} now!"),
                format!("“{phrase}”, пожалуйста."),
                format!("Zəhmət olmasa, {phrase}."),
                format!("{phrase} сейчас"),
                format!("{phrase} indi"),
            ] {
                assert_eq!(read(&text), Some(OwnerCommand::CleanServer), "{text}");
                assert_eq!(read_in(&text, Some("shop")), Some(OwnerCommand::CleanServer), "{text}");
            }
        }
        for text in [
            "SERVERİ TƏMİZLƏ",
            "İndi serveri təmizlə!",
            "DISCORDU TƏMİZLƏ İNDİ",
            "Пожалуйста, очисти дискорд СЕЙЧАС.",
        ] {
            assert_eq!(read(text), Some(OwnerCommand::CleanServer), "{text}");
        }
    }

    #[test]
    fn doesnt_hear_the_clean_in_a_message_that_names_a_project() {
        for phrase in CLEAN_PHRASES {
            for (text, wish) in [
                (format!("shop: {phrase}"), phrase.to_owned()),
                (format!("The Shop - please {phrase}"), format!("please {phrase}")),
                (format!("shop: {phrase} сейчас"), format!("{phrase} сейчас")),
                (format!("shop: {phrase} indi"), format!("{phrase} indi")),
            ] {
                let task = OwnerCommand::NewTask {
                    project: shop(),
                    text: wish,
                };
                assert_eq!(read(&text), Some(task.clone()), "{text}");
                assert_eq!(read_in(&text, Some("blog")), Some(task), "{text}");
            }
            let words: Vec<&str> = phrase.split(' ').collect();
            for place in 0..=words.len() {
                let text = [&words[..place], &["shop"][..], &words[place..]].concat().join(" ");
                assert_eq!(read(&text), None, "{text}");
                assert_eq!(read_in(&text, Some("shop")), None, "{text}");
            }
        }
        for text in [
            "clean the shop server",
            "Please clean up the Shop Discord server now",
            "почисти сервер shop",
            "почисти сервер shop сейчас",
            "shop serveri təmizlə indi",
        ] {
            assert_eq!(read(text), None, "{text}");
            assert_eq!(read_in(text, Some("blog")), None, "{text}");
        }
    }

    #[test]
    fn doesnt_hear_the_clean_in_a_message_that_names_a_feature() {
        for phrase in CLEAN_PHRASES {
            for text in [
                format!("{phrase} #3"),
                format!("3 {phrase}"),
                format!("Please {phrase} 12 now"),
            ] {
                assert_eq!(read(&text), None, "{text}");
                assert_eq!(read_in(&text, Some("shop")), None, "{text}");
            }
        }
        assert_eq!(read("clean the server 2"), None);
        assert_eq!(read("clean up server #4, please"), None);
    }

    #[test]
    fn leaves_the_clean_to_a_model_when_a_project_is_called_like_its_phrase() {
        let projects = IndexMap::from([("server".to_owned(), ProjectConfig::default())]);

        for text in [
            "clean the server",
            "clean up the Discord server",
            "server: clean discord",
        ] {
            assert_ne!(
                read_command(text, &projects, None),
                Some(OwnerCommand::CleanServer),
                "{text}"
            );
        }
        assert_eq!(
            read_command("clean discord", &projects, None),
            Some(OwnerCommand::CleanServer)
        );
    }

    #[test]
    fn hears_the_clean_only_in_its_phrases() {
        assert_eq!(read("continue"), Some(OwnerCommand::Resume(WorkTarget::Office)));
        for text in [
            "clean",
            "clean up",
            "please clean",
            "clean the kitchen",
            "server",
            "discord",
            "почисти",
            "təmizlə",
        ] {
            assert_eq!(read(text), None, "{text}");
            assert_eq!(read_in(text, Some("shop")), None, "{text}");
        }
    }

    #[test]
    fn has_no_phrase_that_stands_for_two_things() {
        let commands = COMMAND_PHRASES.iter().flat_map(|(_, phrases)| phrases.iter());
        let answers = SERVER_PHRASES.iter().flat_map(|(_, phrases)| phrases.iter());
        let mut seen = HashSet::new();
        for phrase in commands.chain(answers) {
            assert!(seen.insert(*phrase), "{phrase} is there twice");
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
