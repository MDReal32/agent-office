use super::brain_section::BrainSection;
use super::constants::RECENT_DECISIONS_LENGTH;

/// The brain for an agent that builds, reviews or answers: all of it but the older decisions. They grow with every
/// feature, seldom touch the next one, and would be paid for again on every turn. The file at `path` has them.
pub fn describe_brain(text: &str, path: &str) -> String {
    let heading = format!("## {}", BrainSection::Decisions.heading());
    let lines: Vec<&str> = text.trim().lines().collect();
    let Some(start) = lines.iter().position(|line| line.trim_end() == heading) else {
        return lines.join("\n");
    };
    let end = lines[start + 1..]
        .iter()
        .position(|line| line.starts_with("## "))
        .map_or(lines.len(), |offset| start + 1 + offset);
    let decisions = &lines[start + 1..end];

    let mut length = 0;
    let shown = decisions
        .iter()
        .rev()
        .take_while(|line| {
            length += line.len();
            length <= RECENT_DECISIONS_LENGTH
        })
        .count();
    let first = next_entry(decisions, decisions.len() - shown);
    let older = decisions[..first].iter().filter(|line| line.starts_with("- ")).count();
    if older == 0 {
        return lines.join("\n");
    }
    let note = format!(
        "\nThe newest ones. {older} older ones are in `{path}`: search it for the names your work touches before you decide something anew.\n"
    );

    [&lines[..=start], &[note.as_str()], &decisions[first..], &lines[end..]]
        .concat()
        .join("\n")
}

/// Where the first whole entry at or after `from` begins, so none is shown without its beginning.
fn next_entry(decisions: &[&str], from: usize) -> usize {
    decisions[from..]
        .iter()
        .position(|line| line.starts_with("- "))
        .map_or(decisions.len(), |offset| from + offset)
}

#[cfg(test)]
mod tests {
    use super::describe_brain;

    #[test]
    fn leaves_out_the_older_decisions_alone_and_says_where_they_are() {
        let decisions: Vec<String> = (1..=40)
            .map(|number| format!("- Decision {number}: {}\n  Why: it fits.", "x".repeat(300)))
            .collect();
        let brain = format!(
            "# Brain\n\n## Vision\n\n- Calm.\n\n## Decisions\n\n{}\n\n## Never do this\n\n- R1: No purple.\n",
            decisions.join("\n")
        );

        let shown = describe_brain(&brain, "docs/brain.md");

        assert!(shown.len() < 7000, "{}", shown.len());
        assert!(shown.contains("- Calm.") && shown.contains("- R1: No purple."));
        assert!(shown.contains("Decision 40:") && !shown.contains("Decision 1:"));
        assert!(shown.contains("older ones are in `docs/brain.md`"));
        let first = shown
            .lines()
            .skip_while(|line| !line.starts_with("The newest"))
            .nth(2)
            .unwrap();
        assert!(first.starts_with("- Decision"), "{first}");
    }

    #[test]
    fn shows_a_short_brain_as_it_is() {
        for brain in ["# Brain\n\n## Decisions\n\n- One.\n\n## Lessons", "- R1: No purple."] {
            assert_eq!(describe_brain(brain, "docs/brain.md"), brain);
        }
    }
}
