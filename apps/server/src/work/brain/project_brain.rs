use super::brain_rule::BrainRule;
use super::brain_section::BrainSection;
use crate::work::tasks::decision::Decision;
use crate::work::text::one_line::one_line;

const INTRODUCTION: &str = "# Project brain\n\nWhat the agent office knows of this project. The coordinator reads it before every plan, and a builder checks its work against every rule, `R1` and on, before each pull request. The office adds to it; anything here can be corrected by hand. A line marked *(guess)* was read from the repository and nobody confirmed it.\n";

const OWNER_MARK: &str = "*(owner)*";

const GUESS_MARK: &str = "*(guess)*";

/// The brain's file, changed a line at a time so what people wrote in it stays as they wrote it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectBrain {
    text: String,
}

impl ProjectBrain {
    pub fn empty() -> Self {
        let sections: String = BrainSection::ALL
            .iter()
            .map(|section| format!("\n## {}\n", section.heading()))
            .collect();

        Self {
            text: format!("{INTRODUCTION}{sections}"),
        }
    }

    pub fn read(text: &str) -> Self {
        Self { text: text.to_owned() }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    /// Whether it says anything beside what the owner corrected, so nobody needs to learn the project.
    pub fn is_learned(&self) -> bool {
        self.text
            .lines()
            .filter(|line| !line.trim().is_empty() && !line.starts_with('#') && !line.contains(OWNER_MARK))
            .any(|line| !INTRODUCTION.contains(line))
    }

    pub fn rules(&self) -> Vec<BrainRule> {
        self.text.lines().filter_map(read_rule).collect()
    }

    pub fn add_fact(&mut self, section: BrainSection, fact: &str, is_guess: bool) {
        let mark = if is_guess {
            format!(" {GUESS_MARK}")
        } else {
            String::new()
        };
        self.insert(section, &format!("- {}{mark}", one_line(fact)));
    }

    /// What the owner corrected, for good.
    pub fn add_owner_rule(&mut self, rule: &str) -> String {
        self.number_rule(BrainSection::NeverDoThis, &format!("{} {OWNER_MARK}", one_line(rule)))
    }

    pub fn add_rule(&mut self, section: BrainSection, rule: &str, is_guess: bool) -> String {
        let mark = if is_guess {
            format!(" {GUESS_MARK}")
        } else {
            String::new()
        };

        self.number_rule(section, &format!("{}{mark}", one_line(rule)))
    }

    pub fn add_lesson(&mut self, lesson: &str) -> String {
        self.add_rule(BrainSection::Lessons, lesson, false)
    }

    /// Notes a decision once, since the office may do its part of a step again after it was stopped.
    pub fn add_decision(&mut self, date: &str, decision: &Decision) {
        let rejected = if decision.rejected.trim().is_empty() {
            String::new()
        } else {
            format!(" Rejected: {}", one_line(&decision.rejected))
        };
        let line = format!(
            "- {date}: {} Why: {}{rejected}",
            one_line(&decision.decision),
            one_line(&decision.reason)
        );
        if !self.text.lines().any(|known| known == line) {
            self.insert(BrainSection::Decisions, &line);
        }
    }

    /// Adds a rule with the next free number, or answers the one that already says the same.
    fn number_rule(&mut self, section: BrainSection, rule: &str) -> String {
        let rules = self.rules();
        if let Some(known) = rules.iter().find(|known| known.text.eq_ignore_ascii_case(rule)) {
            return known.id.clone();
        }
        let next = rules
            .iter()
            .filter_map(|rule| rule.id.trim_start_matches('R').parse::<u32>().ok())
            .max()
            .unwrap_or(0)
            + 1;
        let id = format!("R{next}");
        self.insert(section, &format!("- {id}: {rule}"));

        id
    }

    /// Puts a line at the end of a section, making the section when the file has none.
    fn insert(&mut self, section: BrainSection, line: &str) {
        let heading = format!("## {}", section.heading());
        let mut lines: Vec<&str> = self.text.lines().collect();
        let Some(start) = lines.iter().position(|text| text.trim_end() == heading) else {
            self.text = format!("{}\n\n{heading}\n\n{line}\n", self.text.trim_end());
            return;
        };
        let end = lines[start + 1..]
            .iter()
            .position(|text| text.starts_with("## "))
            .map_or(lines.len(), |offset| start + 1 + offset);
        let last = (start..end)
            .rev()
            .find(|&index| !lines[index].trim().is_empty())
            .unwrap_or(start);
        if last == start {
            lines.insert(last + 1, "");
            lines.insert(last + 2, line);
        } else {
            lines.insert(last + 1, line);
        }
        self.text = format!("{}\n", lines.join("\n").trim_end());
    }
}

fn read_rule(line: &str) -> Option<BrainRule> {
    let (id, text) = line.strip_prefix("- R")?.split_once(':')?;
    let is_number = !id.is_empty() && id.chars().all(|digit| digit.is_ascii_digit());

    is_number.then(|| BrainRule {
        id: format!("R{id}"),
        text: text.trim().to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::ProjectBrain;
    use crate::work::brain::brain_section::BrainSection;
    use crate::work::tasks::decision::Decision;

    #[test]
    fn numbers_rules_across_the_sections_and_keeps_each_once() {
        let mut brain = ProjectBrain::empty();

        assert_eq!(brain.add_lesson("Show an error when the network\nis gone."), "R1");
        assert_eq!(brain.add_owner_rule("Never use a purple button."), "R2");
        assert_eq!(brain.add_lesson("show an error when the network is gone."), "R1");

        let rules: Vec<String> = brain
            .rules()
            .iter()
            .map(|rule| format!("{} {}", rule.id, rule.text))
            .collect();
        assert_eq!(
            rules,
            [
                "R2 Never use a purple button. *(owner)*",
                "R1 Show an error when the network is gone."
            ]
        );
    }

    #[test]
    fn still_has_to_be_learned_when_it_holds_only_the_owners_rules() {
        let mut brain = ProjectBrain::empty();
        brain.add_owner_rule("Never use a purple button.");
        assert!(!brain.is_learned());

        brain.add_fact(BrainSection::Vision, "A shop for books.", true);
        assert!(brain.is_learned());
    }

    #[test]
    fn adds_to_the_end_of_a_section_and_leaves_the_rest_as_people_wrote_it() {
        let mut brain = ProjectBrain::read("# Ours\n\n## Vision\n\n- Calm.\n\n## Taste\n\nBig photos.\n");

        brain.add_fact(BrainSection::Vision, "For families.", true);
        brain.add_decision(
            "2026-12-25",
            &Decision {
                decision: "Lists are private.".to_owned(),
                reason: "Nobody asked to share them.".to_owned(),
                rejected: "Public lists.".to_owned(),
            },
        );

        assert_eq!(
            brain.text(),
            "# Ours\n\n## Vision\n\n- Calm.\n- For families. *(guess)*\n\n## Taste\n\nBig photos.\n\n## Decisions\n\n- 2026-12-25: Lists are private. Why: Nobody asked to share them. Rejected: Public lists.\n"
        );
    }
}
