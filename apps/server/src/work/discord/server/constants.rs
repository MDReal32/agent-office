use std::time::Duration;

use super::history_list::HistoryList;

/// What the office made in the server.
pub const SERVER_PLACES: &str = "discord-server";

pub const TEXT_CHANNEL: u64 = 0;
pub const VOICE_CHANNEL: u64 = 2;
pub const CATEGORY: u64 = 4;
pub const ANNOUNCEMENT_CHANNEL: u64 = 5;
pub const STAGE_CHANNEL: u64 = 13;
pub const FORUM_CHANNEL: u64 = 15;
pub const MEDIA_CHANNEL: u64 = 16;

/// The kinds of channels that hold messages, those that hold public threads, a forum's posts among them,
/// and those that hold private ones.
pub const MESSAGE_KINDS: [u64; 4] = [TEXT_CHANNEL, VOICE_CHANNEL, ANNOUNCEMENT_CHANNEL, STAGE_CHANNEL];
pub const PUBLIC_THREAD_KINDS: [u64; 4] = [TEXT_CHANNEL, ANNOUNCEMENT_CHANNEL, FORUM_CHANNEL, MEDIA_CHANNEL];
pub const PRIVATE_THREAD_KINDS: [u64; 1] = [TEXT_CHANNEL];

/// What has to be empty before the clean deletes a channel: its newest message, and its newest public
/// and private thread that was put away. The active threads are read for the whole server at once.
pub const HISTORY_LISTS: [HistoryList; 3] = [
    HistoryList {
        kinds: &MESSAGE_KINDS,
        path: "messages?limit=1",
        list: "",
    },
    HistoryList {
        kinds: &PUBLIC_THREAD_KINDS,
        path: "threads/archived/public?limit=1",
        list: "/threads",
    },
    HistoryList {
        kinds: &PRIVATE_THREAD_KINDS,
        path: "threads/archived/private?limit=1",
        list: "/threads",
    },
];

/// Where Discord's answer about a server names the channels a community server needs, which stay.
pub const COMMUNITY_CHANNELS: [&str; 3] = [
    "rules_channel_id",
    "public_updates_channel_id",
    "safety_alerts_channel_id",
];

/// The rights of a role that has none.
pub const NO_PERMISSIONS: &str = "0";

/// What the roles of the coordinator, the builder, the reviewer and the tester are called, alone or
/// after the colleague's own name.
pub const ROLE_TITLES: [&str; 4] = ["Coordinator", "Builder", "Reviewer", "QA"];

pub const GENERAL_CHANNEL: &str = "general";
pub const GENERAL_TOPIC: &str = "You and the coordinator, about the office itself or several projects.";

/// A project channel's topic is these around the project's name.
pub const PROJECT_TOPIC_START: &str = "You and the coordinator, only about ";
pub const PROJECT_TOPIC_END: &str = ". Each task has a message, and the agents talk in its thread.";

/// The office's own id, made once, which its mark in a server carries.
pub const OFFICE_ID: &str = "office-id";
pub const OFFICE_ID_BYTES: usize = 6;

/// The line at the end of the `general` channel's topic that says which office uses the server, around
/// the office's name and id.
pub const MARK_START: &str = "Used by the office “";
pub const MARK_MIDDLE: &str = "” (";
pub const MARK_END: &str = ").";

/// How long an office's name may be in its mark, as long as Discord lets a server's name be.
pub const MARK_NAME_LIMIT: usize = 100;

/// How many characters Discord lets a text channel's topic have.
pub const TOPIC_LIMIT: usize = 1024;

/// What the office calls one that used the server before offices left marks.
pub const EARLIER_OFFICE: &str = "earlier office";

/// When the owner was asked about a server another office uses, by the server's id and that office's.
pub const SERVER_QUESTION: &str = "discord-server-question:";

/// What the owner last answered about a server, by its id.
pub const SERVER_ANSWER: &str = "discord-server-answer:";

/// The category for the channels of projects the office no longer has.
pub const ARCHIVE_CATEGORY: &str = "archive";

/// The owner's wish for a clean of the server that isn't done yet.
pub const CLEAN_REQUEST: &str = "discord-server-clean";

/// What the owner hears about a clean of a server the bot keeps off.
pub const NO_CLEAN_WHILE_HELD: &str = "I keep off this Discord server until you answer about it, so I don't clean it.";

/// What the owner hears about a clean they asked for before the office went on to another server.
pub const NO_CLEAN_OF_OTHER_SERVER: &str = "I didn't clean the Discord server, because the office is on another one now. Write “clean the server” to clean this one.";

pub const IDEAS_CHANNEL: &str = "ideas";
pub const IDEAS_TOPIC: &str = "One post per idea. The buttons make it a task or close it, and a comment with something better gets a new version.";

pub const APPROVED_TAG: &str = "Approved";
pub const REJECTED_TAG: &str = "Rejected";

/// How many tags a forum may have, and how long a tag's name may be.
pub const FORUM_TAG_LIMIT: usize = 20;
pub const TAG_NAME_LIMIT: usize = 20;

/// The webhook through which the agents speak under their own names.
pub const WEBHOOK_NAME: &str = "Agent office";

/// How long the office waits before it tries again to prepare the server, at first and at most.
pub const PREPARE_RETRY: Duration = Duration::from_secs(5);
pub const PREPARE_RETRY_LIMIT: Duration = Duration::from_mins(10);
