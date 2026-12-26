use std::sync::Arc;

use tokio::sync::Notify;

use super::constants::WORD_LIMIT;
use super::question::Question;
use super::speaker::Speaker;
use super::talk_message::TalkMessage;
use crate::work::clock::Clock;
use crate::work::store::talk_store_service::TalkStoreService;
use crate::work::text::hide_secrets::hide_secrets;

/// The threads the agents talk in, one for each feature. The office keeps them, and Discord shows
/// them.
#[derive(Debug)]
pub struct TalkService {
    pub store: TalkStoreService,
    pub clock: Clock,
    /// Wakes the office's work when somebody's turn came.
    pub moved: Arc<Notify>,
    /// Wakes whoever shows the threads in Discord.
    pub spoken: Notify,
}

impl TalkService {
    pub fn new(store: TalkStoreService, clock: Clock) -> Self {
        Self {
            store,
            clock,
            moved: Arc::default(),
            spoken: Notify::new(),
        }
    }

    /// Says something, in answer to a question when `message` names one.
    pub fn say(&self, message: TalkMessage, is_answer: bool) -> rusqlite::Result<TalkMessage> {
        let message = self.prepare(message);
        let (speaker, to) = (message.speaker, message.to);
        let said = self
            .store
            .add_message(message, |question| question.hear(speaker, to, is_answer))?;
        self.wake();

        Ok(said)
    }

    /// Tells how the work went, which nobody has to answer.
    pub fn report(&self, feature_id: i64, speaker: Speaker, text: &str) {
        let report = TalkMessage {
            is_report: true,
            ..TalkMessage::new(feature_id, speaker, text)
        };
        if let Err(error) = self.say(report, false) {
            tracing::warn!(%error, "a word in a feature's thread can't be kept");
        }
    }

    pub fn ask(&self, question: Question, to: Option<Speaker>) -> rusqlite::Result<Question> {
        let message = self.prepare(TalkMessage {
            to,
            ..TalkMessage::new(question.feature_id, question.asker, &question.text)
        });
        let question = self.store.add_question(
            Question {
                text: message.text.clone(),
                ..question
            },
            message,
        )?;
        self.wake();

        Ok(question)
    }

    /// Ends a question with its last word.
    pub fn close(&self, question: &Question, last_word: TalkMessage) -> rusqlite::Result<()> {
        let now = self.clock.now();
        let message = self.prepare(TalkMessage {
            question_id: Some(question.id),
            to: None,
            ..last_word
        });
        self.store
            .add_message(message, |question| question.closed_at = Some(now))?;
        self.store.finish_turns(question.id)?;
        self.wake();

        Ok(())
    }

    /// Notes that the asker has read what was said to its question, so that it isn't brought back for the
    /// same words again.
    pub fn note_seen(&self, question: &Question) -> rusqlite::Result<()> {
        if question.has_answer {
            self.store
                .change_question(question.id, |question| question.is_answer_seen = true)?;
        }

        Ok(())
    }

    /// The question of a task that nobody has closed yet.
    pub fn open_question(&self, task_id: i64) -> rusqlite::Result<Option<Question>> {
        Ok(self.last_question(task_id)?.filter(Question::is_open))
    }

    pub fn last_question(&self, task_id: i64) -> rusqlite::Result<Option<Question>> {
        let mut questions = self.store.questions()?;
        questions.retain(|question| question.task_id == task_id);

        Ok(questions.pop())
    }

    fn prepare(&self, message: TalkMessage) -> TalkMessage {
        TalkMessage {
            text: hide_secrets(message.text.trim()).chars().take(WORD_LIMIT).collect(),
            created_at: self.clock.now(),
            is_due: message
                .to
                .is_some_and(|to| to != Speaker::Owner && to != message.speaker),
            ..message
        }
    }

    fn wake(&self) {
        self.moved.notify_one();
        self.spoken.notify_one();
    }
}
