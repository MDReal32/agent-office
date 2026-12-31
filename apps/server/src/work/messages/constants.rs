use std::time::Duration;

use super::command_word::CommandWord;
use crate::work::discord::server::server_choice::ServerChoice;

/// The phrases the office knows without asking a model, in English, Russian and Azerbaijani, all in
/// lowercase and without a feature's number.
pub const COMMAND_PHRASES: [(CommandWord, &[&str]); 9] = [
    (
        CommandWord::Status,
        &[
            "status",
            "report",
            "progress",
            "usage",
            "limits",
            "what's up",
            "how is it going",
            "how's it going",
            "what is running",
            "what's running",
            "статус",
            "отчёт",
            "отчет",
            "прогресс",
            "лимиты",
            "как дела",
            "что делаете",
            "status necədir",
            "vəziyyət",
            "vəziyyət necədir",
            "necə gedir",
            "hesabat",
            "limitlər",
        ],
    ),
    (
        CommandWord::Details,
        &[
            "details",
            "yes details",
            "more",
            "tell me more",
            "the rest",
            "подробнее",
            "подробности",
            "ətraflı",
        ],
    ),
    (
        CommandWord::Pause,
        &[
            "pause",
            "stop",
            "hold",
            "pause everything",
            "stop everything",
            "пауза",
            "стоп",
            "останови",
            "остановись",
            "приостанови",
            "поставь на паузу",
            "pauza",
            "dayan",
            "dayandır",
            "fasilə",
        ],
    ),
    (
        CommandWord::Resume,
        &[
            "resume",
            "continue",
            "go on",
            "unpause",
            "продолжай",
            "продолжи",
            "продолжить",
            "возобнови",
            "davam",
            "davam et",
            "davam edin",
        ],
    ),
    (
        CommandWord::Cancel,
        &["cancel", "отмени", "отмена", "отменить", "ləğv", "ləğv et"],
    ),
    (
        CommandWord::First,
        &[
            "first",
            "do first",
            "urgent",
            "prioritize",
            "prioritise",
            "priority",
            "high priority",
            "priority high",
            "priority first",
            "сначала",
            "срочно",
            "приоритет",
            "высокий приоритет",
            "приоритет высокий",
            "əvvəlcə",
            "birinci",
            "təcili",
            "prioritet",
            "yüksək prioritet",
            "prioritet yüksək",
        ],
    ),
    (
        CommandWord::Usual,
        &[
            "normal priority",
            "priority normal",
            "обычный приоритет",
            "приоритет обычный",
            "adi prioritet",
            "prioritet adi",
        ],
    ),
    (
        CommandWord::Last,
        &[
            "last",
            "later",
            "low priority",
            "priority low",
            "priority last",
            "позже",
            "потом",
            "низкий приоритет",
            "приоритет низкий",
            "sonra",
            "aşağı prioritet",
            "prioritet aşağı",
        ],
    ),
    (
        CommandWord::CleanServer,
        &[
            "clean server",
            "clean up server",
            "clean discord",
            "clean up discord",
            "clean discord server",
            "clean up discord server",
            "почисти сервер",
            "очисти сервер",
            "почисти дискорд",
            "очисти дискорд",
            "serveri təmizlə",
            "server təmizlə",
            "discordu təmizlə",
        ],
    ),
];

/// The owner's answers about a Discord server another office uses, in English, Russian and Azerbaijani,
/// all in lowercase. They are understood only while the bot keeps off such a server, so “continue”
/// alone still means resume.
pub const SERVER_PHRASES: [(ServerChoice, &[&str]); 3] = [
    (
        ServerChoice::ContinueHere,
        &[
            "continue here",
            "use this server",
            "продолжай здесь",
            "продолжить здесь",
            "burada davam et",
            "burada davam",
        ],
    ),
    (ServerChoice::NewServer, &["new server", "новый сервер", "yeni server"]),
    (
        ServerChoice::NotThisServer,
        &["not this server", "не этот сервер", "bu server yox"],
    ),
];

/// Words around a command that change nothing.
pub const FILLER_WORDS: [&str; 16] = [
    "please",
    "pls",
    "the",
    "task",
    "feature",
    "now",
    "пожалуйста",
    "задачу",
    "задача",
    "задачи",
    "сейчас",
    "zəhmət",
    "olmasa",
    "tapşırıq",
    "tapşırığı",
    "indi",
];

/// What a correction starts with, and isn't part of the rule.
pub const RULE_MARKS: [&str; 10] = [
    "rule:",
    "remember:",
    "remember that",
    "remember,",
    "правило:",
    "запомни:",
    "запомни,",
    "запомни что",
    "qayda:",
    "yadda saxla:",
];

/// What a correction starts with, and is part of the rule.
pub const RULE_STARTS: [&str; 6] = ["never", "always", "никогда", "всегда", "heç vaxt", "həmişə"];

pub const HELP: &str = "Just tell me what you want, like “project: add a wish list”. I also know “status”, “pause”, “resume”, “pause #3”, “resume #3”, “cancel #3”, “#3 first”, “#3 last”, the same for a whole project like “project: pause” or “project: first”, and rules like “project: never …”. And “clean the server” takes out of Discord what the office doesn't use.";

/// How the office takes on a task, in turn, so it doesn't say the same thing every time.
pub const TASK_OPENINGS: [&str; 4] = ["Good one.", "On it.", "Nice, I like it.", "Sure, let's do it."];

/// How often the office looks whether the owner stopped writing.
pub const SILENCE_LOOK: Duration = Duration::from_millis(500);

/// How often the office looks at messages it couldn't answer yet.
pub const MESSAGE_LOOK: Duration = Duration::from_secs(10);

pub const ANSWER_TRIES: u32 = 3;

pub const STATUS_READING_TIMEOUT: Duration = Duration::from_secs(8);

/// How many tries the message being worked on took, as its id and their number.
pub const MESSAGE_TRIES: &str = "message-tries";

/// How many characters of a message its answer names it by.
pub const MESSAGE_QUOTE_LENGTH: usize = 80;

/// The last message the owner heard is kept until the plan's limits allow it to be read.
pub const KEPT_MESSAGE: &str = "kept-message";
