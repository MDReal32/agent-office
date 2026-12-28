use std::collections::{HashMap, VecDeque};

use super::brief_study::BriefStudy;
use super::brief_study_step::BriefStudyStep;
use super::next_study::NextStudy;

/// The studies asked for, which run one after another, and how each repository's last one stands.
#[derive(Debug, Default)]
pub struct StudyQueue {
    waiting: VecDeque<WaitingStudy>,
    studies: HashMap<String, BriefStudy>,
    is_worked_on: bool,
}

#[derive(Debug)]
struct WaitingStudy {
    repository: String,
    waits_for_limit: bool,
}

impl StudyQueue {
    pub fn study_of(&self, repository: &str) -> BriefStudy {
        self.studies.get(repository).cloned().unwrap_or_default()
    }

    pub fn is_under_way(&self, repository: &str) -> bool {
        matches!(
            self.study_of(repository),
            BriefStudy::Waiting | BriefStudy::Running { .. }
        )
    }

    /// Puts a repository last. A study a person asked for by itself doesn't wait for the limit.
    pub fn add(&mut self, repository: &str, waits_for_limit: bool) {
        let starts_now = !self.is_worked_on && self.waiting.is_empty() && !waits_for_limit;
        let study = if starts_now {
            BriefStudy::Running {
                step: BriefStudyStep::Reading,
            }
        } else {
            BriefStudy::Waiting
        };
        self.set(repository, study);
        self.waiting.push_back(WaitingStudy {
            repository: repository.to_owned(),
            waits_for_limit,
        });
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
}

#[cfg(test)]
mod tests {
    use super::StudyQueue;
    use crate::brief::brief_study::BriefStudy;
    use crate::brief::next_study::NextStudy;

    #[test]
    fn lets_a_single_study_pass_the_ones_that_wait_for_the_limit() {
        let mut queue = StudyQueue::default();
        queue.add("shop", true);
        assert!(queue.start_work());
        assert_eq!(queue.take_next(false), NextStudy::AfterTheLimit);
        queue.add("blog", false);

        assert!(!queue.start_work(), "one at a time");
        assert_eq!(queue.study_of("blog"), BriefStudy::Waiting);
        assert_eq!(queue.take_next(false), NextStudy::Repository("blog".to_owned()));
        assert_eq!(queue.take_next(false), NextStudy::AfterTheLimit);
        assert_eq!(queue.take_next(true), NextStudy::Repository("shop".to_owned()));
        assert_eq!(queue.take_next(true), NextStudy::Nothing);
        assert!(queue.start_work(), "the next study starts the work again");
    }
}
