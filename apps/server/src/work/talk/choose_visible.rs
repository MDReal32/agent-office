use super::question::Question;
use super::speaker::Speaker;
use super::talk_message::TalkMessage;

/// What of a thread `speaker` may read. The tester judges the app as a stranger to how it was built, so
/// it sees only what was said to it or by it, and the owner's words.
pub fn choose_visible(messages: Vec<TalkMessage>, questions: &[Question], speaker: Speaker) -> Vec<TalkMessage> {
    let is_own_question = |id: Option<i64>| {
        questions
            .iter()
            .any(|question| Some(question.id) == id && question.asker == speaker)
    };
    let mut visible = messages;
    visible.retain(|message| {
        !message.is_report
            && (speaker != Speaker::Tester
                || message.speaker == speaker
                || message.speaker == Speaker::Owner
                || message.to == Some(speaker)
                || is_own_question(message.question_id))
    });

    visible
}

#[cfg(test)]
mod tests {
    use super::choose_visible;
    use crate::work::talk::question::Question;
    use crate::work::talk::speaker::Speaker;
    use crate::work::talk::talk_message::TalkMessage;

    #[test]
    fn hides_from_the_tester_how_it_was_built() {
        let said = |speaker, to, question_id, text: &str| TalkMessage {
            to,
            question_id,
            ..TalkMessage::new(1, speaker, text)
        };
        let messages = vec![
            said(Speaker::Builder, Some(Speaker::Reviewer), None, "I kept it in a file."),
            said(Speaker::Builder, Some(Speaker::Tester), None, "Try a long name."),
            said(Speaker::Tester, None, Some(1), "Is an empty list right?"),
            said(Speaker::Coordinator, None, Some(1), "Yes, with a hint."),
            said(Speaker::Owner, None, None, "No hint."),
            TalkMessage {
                is_report: true,
                ..said(Speaker::Builder, None, None, "It's built.")
            },
        ];
        let questions = [Question {
            id: 1,
            ..Question::new(1, 9, Speaker::Tester, "Is an empty list right?")
        }];
        let read = |speaker| -> Vec<String> {
            choose_visible(messages.clone(), &questions, speaker)
                .into_iter()
                .map(|message| message.text)
                .collect()
        };

        assert_eq!(
            read(Speaker::Tester),
            [
                "Try a long name.",
                "Is an empty list right?",
                "Yes, with a hint.",
                "No hint."
            ]
        );
        assert_eq!(read(Speaker::Builder).len(), 5);
    }
}
