use super::note_kind::NoteKind;
use super::owner_note::OwnerNote;

const WAS_AWAY: &str = "I was offline for a bit. What you missed:";

/// One message out of all its notes. Several questions are numbered, so each can be answered by its
/// number.
pub fn write_owner_message(notes: &[OwnerNote], was_away: bool) -> String {
    let texts = |kind: NoteKind| -> Vec<&str> {
        notes
            .iter()
            .filter(|note| note.kind == kind)
            .map(|note| note.text.trim())
            .collect()
    };
    let mut parts = Vec::new();
    if was_away {
        parts.push(WAS_AWAY.to_owned());
    }
    parts.extend(texts(NoteKind::ProductionDown).into_iter().map(str::to_owned));
    parts.extend(texts(NoteKind::Reply).into_iter().map(str::to_owned));
    parts.extend(write_questions(&texts(NoteKind::Question)));
    parts.extend(texts(NoteKind::Release).into_iter().map(str::to_owned));
    let news = texts(NoteKind::News).join("\n");
    if !news.is_empty() {
        parts.push(news);
    }

    parts.join("\n\n")
}

fn write_questions(questions: &[&str]) -> Option<String> {
    if questions.len() < 2 {
        return questions.first().map(|&question| question.to_owned());
    }
    let lines: Vec<String> = questions
        .iter()
        .enumerate()
        .map(|(index, question)| format!("{}. {question}", index + 1))
        .collect();

    Some(format!("I need you for {} things:\n{}", lines.len(), lines.join("\n")))
}

#[cfg(test)]
mod tests {
    use super::write_owner_message;
    use crate::work::owner::owner_note::OwnerNote;

    #[test]
    fn numbers_several_questions_and_leaves_one_as_it_is() {
        let questions = [OwnerNote::question("a", "Red?"), OwnerNote::question("b", "Blue?")];

        assert_eq!(write_owner_message(&questions[..1], false), "Red?");
        assert_eq!(
            write_owner_message(&questions, false),
            "I need you for 2 things:\n1. Red?\n2. Blue?"
        );
    }

    #[test]
    fn tells_everything_after_a_break_in_one_summary() {
        let notes = [
            OwnerNote::reply("Paused."),
            OwnerNote::news("a", "One."),
            OwnerNote::news("b", "Two."),
        ];

        assert_eq!(
            write_owner_message(&notes, true),
            "I was offline for a bit. What you missed:\n\nPaused.\n\nOne.\nTwo."
        );
    }
}
