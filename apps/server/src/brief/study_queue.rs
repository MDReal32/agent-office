use std::collections::{HashMap, VecDeque};

use super::asked_study::AskedStudy;
use super::brief_study::BriefStudy;
use super::brief_study_step::BriefStudyStep;
use super::next_study::NextStudy;

/// The studies asked for, which run one after another, and how each repository's last one stands.
#[derive(Debug, Default)]
pub struct StudyQueue {
    running: Option<AskedStudy>,
    waiting: VecDeque<AskedStudy>,
    studies: HashMap<String, BriefStudy>,
    is_worked_on: bool,
}

impl StudyQueue {
    pub fn study_of(&self, repository: &str) -> BriefStudy {
        self.studies.get(repository).cloned().unwrap_or_default()
    }

    pub fn is_running(&self, repository: &str) -> bool {
        matches!(self.study_of(repository), BriefStudy::Running { .. })
    }

    pub fn is_waiting(&self, repository: &str) -> bool {
        self.waiting.iter().any(|study| study.repository == repository)
    }

    /// Puts a study last, or in the place of the one that waits for the same repository.
    pub fn add(&mut self, study: AskedStudy) {
        let starts_now = !self.is_worked_on && self.waiting.is_empty() && !study.waits_for_limit;
        let state = if starts_now {
            BriefStudy::Running {
                step: BriefStudyStep::Reading,
            }
        } else {
            BriefStudy::Waiting
        };
        self.set(&study.repository, state);
        match self
            .waiting
            .iter_mut()
            .find(|waiting| waiting.repository == study.repository)
        {
            Some(waiting) => *waiting = study,
            None => self.waiting.push_back(study),
        }
    }

    /// Every study that isn't finished, the running one first.
    pub fn unfinished(&self) -> Vec<AskedStudy> {
        self.running.iter().chain(&self.waiting).cloned().collect()
    }

    /// Whether the caller is the one to work on the queue now.
    pub fn start_work(&mut self) -> bool {
        !std::mem::replace(&mut self.is_worked_on, true)
    }

    /// Takes the first study that may start. When none is left, the work on the queue is over.
    pub fn take_next(&mut self, may_start: bool) -> NextStudy {
        let first = self
            .waiting
            .iter()
            .position(|study| may_start || !study.waits_for_limit);
        if let Some(study) = first.and_then(|index| self.waiting.remove(index)) {
            self.running = Some(study.clone());
            return NextStudy::Repository(study.repository);
        }
        if self.waiting.is_empty() {
            self.is_worked_on = false;
            return NextStudy::Nothing;
        }

        NextStudy::AfterTheLimit
    }

    pub fn set(&mut self, repository: &str, study: BriefStudy) {
        self.studies.insert(repository.to_owned(), study);
    }

    pub fn finish(&mut self, repository: &str, ended: BriefStudy) {
        self.running = None;
        self.set(repository, ended);
    }
}

#[cfg(test)]
mod tests {
    use super::StudyQueue;
    use crate::brief::asked_study::AskedStudy;
    use crate::brief::brief_study::BriefStudy;
    use crate::brief::next_study::NextStudy;

    fn asked(repository: &str, waits_for_limit: bool) -> AskedStudy {
        AskedStudy {
            repository: repository.to_owned(),
            waits_for_limit,
        }
    }

    #[test]
    fn lets_a_single_study_pass_the_ones_that_wait_for_the_limit() {
        let mut queue = StudyQueue::default();
        queue.add(asked("shop", true));
        assert!(queue.start_work());
        assert_eq!(queue.take_next(false), NextStudy::AfterTheLimit);
        queue.add(asked("blog", false));

        assert!(!queue.start_work(), "one at a time");
        assert_eq!(queue.study_of("blog"), BriefStudy::Waiting);
        assert_eq!(queue.take_next(false), NextStudy::Repository("blog".to_owned()));
        assert_eq!(queue.unfinished(), [asked("blog", false), asked("shop", true)]);
        queue.finish("blog", BriefStudy::Idle);
        assert_eq!(queue.take_next(false), NextStudy::AfterTheLimit);
        assert_eq!(queue.take_next(true), NextStudy::Repository("shop".to_owned()));
        queue.finish("shop", BriefStudy::Idle);
        assert_eq!(queue.take_next(true), NextStudy::Nothing);
        assert!(queue.unfinished().is_empty());
        assert!(queue.start_work(), "the next study starts the work again");
    }

    #[test]
    fn starts_a_waiting_study_once_somebody_asks_for_it_by_itself() {
        let mut queue = StudyQueue::default();
        queue.add(asked("shop", true));
        queue.add(asked("shop", false));

        assert_eq!(queue.unfinished(), [asked("shop", false)]);
        assert_eq!(queue.take_next(false), NextStudy::Repository("shop".to_owned()));
    }
}
