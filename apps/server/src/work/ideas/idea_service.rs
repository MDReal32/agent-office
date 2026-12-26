use std::sync::Arc;

use tokio::sync::Notify;

use super::constants::IDEA_RETRY;
use super::idea::Idea;
use super::idea_state::IdeaState;
use super::idea_word::IdeaWord;
use crate::work::clock::Clock;
use crate::work::store::idea_store_service::IdeaStoreService;
use crate::work::talk::constants::WORD_LIMIT;
use crate::work::talk::speaker::Speaker;
use crate::work::text::hide_secrets::hide_secrets;

/// The ideas the office has for the owner. The office keeps them, and Discord shows them in a forum.
#[derive(Debug)]
pub struct IdeaService {
    pub store: IdeaStoreService,
    pub clock: Clock,
    /// Wakes the office's work when the owner decided or said something.
    pub moved: Arc<Notify>,
    /// Wakes whoever shows the ideas in Discord.
    pub changed: Notify,
}

impl IdeaService {
    pub fn new(store: IdeaStoreService, clock: Clock, moved: Arc<Notify>) -> Self {
        Self {
            store,
            clock,
            moved,
            changed: Notify::new(),
        }
    }

    pub fn add(&self, project: &str, speaker: Speaker, title: &str, text: &str) -> rusqlite::Result<Idea> {
        let first = self.prepare(IdeaWord::version(speaker, text));
        let idea = self.store.add(Idea::new(project, &hide_secrets(title.trim()), first))?;
        self.changed.notify_one();

        Ok(idea)
    }

    /// Adds what the owner wrote in the post, once.
    pub fn comment(&self, id: i64, text: &str, message_id: &str) -> rusqlite::Result<()> {
        let word = self.prepare(IdeaWord {
            message_id: Some(message_id.to_owned()),
            ..IdeaWord::new(Speaker::Owner, text)
        });
        self.store.change(id, |idea| {
            if idea.find_word(message_id).is_some() {
                return;
            }
            let explains = idea.state == IdeaState::Rejected && idea.reason.is_none();
            if explains {
                idea.reason = Some(word.text.clone());
                idea.is_settled = false;
            }
            idea.is_closed = false;
            idea.tries = 0;
            idea.words.push(word);
        })?;
        self.wake();

        Ok(())
    }

    /// Notes what the owner decided, unless they did before, and answers whether it was still open. Of
    /// several versions they mean `word`, or else the newest. A refusal's reason is what they said
    /// about it.
    pub fn decide(
        &self,
        id: i64,
        verdict: IdeaState,
        word: Option<usize>,
        reason: Option<String>,
    ) -> rusqlite::Result<bool> {
        let mut was_open = false;
        self.store.change(id, |idea| {
            was_open = idea.state == IdeaState::Open;
            if !was_open {
                return;
            }
            let word = word.unwrap_or_else(|| idea.newest_version());
            idea.state = verdict;
            idea.tries = 0;
            idea.retry_at = 0;
            if verdict == IdeaState::Approved {
                idea.approved_word = Some(word);
                return;
            }
            let said = idea.comments_after(word).join(" ");
            idea.reason = reason.or(Some(said)).filter(|reason| !reason.trim().is_empty());
            idea.is_settled = idea.reason.is_none();
        })?;
        self.wake();

        Ok(was_open)
    }

    /// Answers the first `heard` words of the post, unless the owner decided meanwhile.
    pub fn answer(&self, id: i64, heard: usize, answer: Option<IdeaWord>) -> rusqlite::Result<()> {
        let answer = answer.map(|answer| self.prepare(answer));
        self.store.change(id, |idea| {
            idea.tries = 0;
            for word in idea.words.iter_mut().take(heard) {
                word.is_answered |= word.speaker == Speaker::Owner;
            }
            if idea.state == IdeaState::Open {
                idea.words.extend(answer);
            }
        })?;
        self.wake();

        Ok(())
    }

    /// Notes that the office did what the verdict asks of it, with what there is to say about that.
    pub fn settle(&self, id: i64, word: Option<IdeaWord>) -> rusqlite::Result<()> {
        let word = word.map(|word| self.prepare(word));
        self.store.change(id, |idea| {
            idea.tries = 0;
            idea.is_settled = true;
            idea.words.extend(word);
        })?;
        self.wake();

        Ok(())
    }

    /// Leaves an idea alone for a while after something about it failed.
    pub fn put_off(&self, id: i64) -> rusqlite::Result<()> {
        let now = self.clock.now();
        self.store.change(id, |idea| {
            idea.tries += 1;
            idea.retry_at = now + i64::from(idea.tries) * IDEA_RETRY;
        })?;

        Ok(())
    }

    /// Goes by it that the owner deleted the post.
    pub fn drop_post(&self, id: i64) -> rusqlite::Result<()> {
        self.store.change(id, |idea| {
            idea.is_closed = true;
            if idea.state == IdeaState::Open {
                idea.state = IdeaState::Dropped;
            }
        })?;

        Ok(())
    }

    /// Forgets every post, since the forum they were in isn't the owner's any more. Open ideas get new
    /// ones.
    pub fn forget_posts(&self) -> rusqlite::Result<()> {
        for idea in self.store.ideas()? {
            self.store.change(idea.id, |idea| {
                idea.post_id = None;
                idea.is_posting = false;
                idea.is_closed = idea.state != IdeaState::Open;
                for word in &mut idea.words {
                    word.has_buttons = false;
                    if word.speaker != Speaker::Owner {
                        word.message_id = None;
                    }
                }
            })?;
        }

        Ok(())
    }

    fn prepare(&self, word: IdeaWord) -> IdeaWord {
        IdeaWord {
            text: hide_secrets(word.text.trim()).chars().take(WORD_LIMIT).collect(),
            created_at: self.clock.now(),
            ..word
        }
    }

    fn wake(&self) {
        self.moved.notify_one();
        self.changed.notify_one();
    }
}
