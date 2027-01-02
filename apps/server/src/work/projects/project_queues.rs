use serde::{Deserialize, Serialize};

/// What the owner wants of the projects' queues, and which of them had a turn.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ProjectQueues {
    pub paused: Vec<String>,
    /// The project the owner put before the others.
    pub first: Option<String>,
    /// The project the owner wrote about last, which goes first while none was put there.
    pub messaged: Option<String>,
    /// The projects that were given an agent, the one that waits longest for its next first.
    turns: Vec<String>,
}

impl ProjectQueues {
    pub fn is_paused(&self, project: &str) -> bool {
        self.paused.iter().any(|paused| paused == project)
    }

    /// Answers whether that changes anything.
    pub fn set_paused(&mut self, project: &str, is_paused: bool) -> bool {
        if self.is_paused(project) == is_paused {
            return false;
        }
        self.paused.retain(|paused| paused != project);
        if is_paused {
            self.paused.push(project.to_owned());
        }

        true
    }

    pub fn note_turn(&mut self, project: &str) {
        self.turns.retain(|earlier| earlier != project);
        self.turns.push(project.to_owned());
    }

    /// How many projects have their turn before this one. The owner's goes first, but never twice in a
    /// row while another has work, so each of them gets on.
    pub fn place_of(&self, project: &str) -> usize {
        let is_preferred = self.first.as_deref().or(self.messaged.as_deref()) == Some(project);
        let had_the_last_turn = self.turns.last().is_some_and(|last| last == project);
        if is_preferred && !had_the_last_turn {
            return 0;
        }

        self.turns
            .iter()
            .position(|earlier| earlier == project)
            .map_or(1, |index| index + 2)
    }
}

#[cfg(test)]
mod tests {
    use super::ProjectQueues;

    fn take_turns(queues: &mut ProjectQueues, count: usize) -> Vec<&'static str> {
        (0..count)
            .map(|_| {
                let next = ["shop", "blog", "bank"]
                    .into_iter()
                    .min_by_key(|project| queues.place_of(project))
                    .unwrap();
                queues.note_turn(next);
                next
            })
            .collect()
    }

    #[test]
    fn gives_every_project_its_turn() {
        assert_eq!(
            take_turns(&mut ProjectQueues::default(), 4),
            ["shop", "blog", "bank", "shop"]
        );
    }

    #[test]
    fn prefers_the_project_the_owner_wrote_about_without_holding_up_the_others() {
        let mut queues = ProjectQueues {
            messaged: Some("bank".to_owned()),
            ..ProjectQueues::default()
        };

        assert_eq!(
            take_turns(&mut queues, 6),
            ["bank", "shop", "bank", "blog", "bank", "shop"]
        );
    }

    #[test]
    fn puts_the_owners_choice_before_what_they_wrote_about_last() {
        let queues = ProjectQueues {
            first: Some("blog".to_owned()),
            messaged: Some("bank".to_owned()),
            ..ProjectQueues::default()
        };

        assert!(queues.place_of("blog") < queues.place_of("bank"));
    }

    #[test]
    fn pauses_a_project_once() {
        let mut queues = ProjectQueues::default();

        assert!(queues.set_paused("shop", true));
        assert!(!queues.set_paused("shop", true));
        assert!(queues.is_paused("shop") && !queues.is_paused("blog"));
        assert!(queues.set_paused("shop", false));
        assert!(!queues.is_paused("shop"));
    }
}
