use serde::Deserialize;
use serde_json::{Value, json};

use super::constants::HELP;
use super::message_kind::MessageKind;
use super::owner_command::OwnerCommand;
use super::queue_place::QueuePlace;

/// A model's reading of a message.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct UnderstoodMessage {
    pub kind: MessageKind,
    /// The project it is about, or nothing.
    pub project: String,
    /// The number of the feature it is about, or 0.
    pub feature: i64,
    /// The task or rule, in the owner's words.
    pub text: String,
    /// The answer to a question.
    pub reply: String,
}

impl UnderstoodMessage {
    pub fn schema() -> Value {
        json!({
            "type": "object",
            "properties": {
                "kind": {
                    "type": "string",
                    "enum": [
                        "new_task", "status", "pause", "resume", "cancel", "first", "usual", "last", "rule",
                        "question", "only_the_owner", "unclear"
                    ]
                },
                "project": { "type": "string" },
                "feature": { "type": "integer" },
                "text": { "type": "string" },
                "reply": { "type": "string" }
            },
            "required": ["kind", "project", "feature", "text", "reply"],
            "additionalProperties": false
        })
    }

    pub fn into_command(self) -> OwnerCommand {
        let id = Some(self.feature).filter(|&id| id > 0);
        let project = Some(self.project).filter(|project| !project.is_empty());
        let place = |place| OwnerCommand::Place { id, place };
        match self.kind {
            MessageKind::NewTask => OwnerCommand::NewTask {
                project,
                text: self.text,
            },
            MessageKind::Rule if !self.text.trim().is_empty() => OwnerCommand::Rule {
                project,
                text: self.text,
            },
            MessageKind::Status => OwnerCommand::Status,
            MessageKind::Pause => OwnerCommand::Pause(id),
            MessageKind::Resume => OwnerCommand::Resume(id),
            MessageKind::Cancel => OwnerCommand::Cancel(id),
            MessageKind::First => place(QueuePlace::First),
            MessageKind::Usual => place(QueuePlace::Usual),
            MessageKind::Last => place(QueuePlace::Last),
            MessageKind::Question if !self.reply.trim().is_empty() => OwnerCommand::Reply(self.reply),
            MessageKind::OnlyTheOwner => OwnerCommand::Reply(
                "That one is only for you. I don't merge to your branch, release to production, delete data or give out permissions."
                    .to_owned(),
            ),
            MessageKind::Question | MessageKind::Rule | MessageKind::Unclear => {
                OwnerCommand::Reply(format!("I'm not sure I got that. {HELP}"))
            }
        }
    }
}
