use super::handoff::Handoff;

pub fn describe_handoff(run: usize, handoff: &Handoff) -> String {
    let note = &handoff.note;
    let mut lines = vec![format!(
        "### Run {run}, {}: {}",
        handoff.phase.describe(),
        handoff.ending.describe()
    )];
    if !handoff.feedback.is_empty() {
        lines.push(format!("It was told to put right: {}", handoff.feedback.join(" ")));
    }
    for (title, text) in [
        ("Done", &note.done),
        ("Next", &note.next),
        ("Tried and failed", &note.failed_attempts),
    ] {
        if !text.trim().is_empty() {
            lines.push(format!("{title}: {}", text.trim()));
        }
    }
    if let Some(commit) = &handoff.commit {
        lines.push(format!("All its folder held is in commit {commit}."));
    }

    lines.join("\n")
}
