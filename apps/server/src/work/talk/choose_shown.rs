use super::constants::{SHOWN_LENGTH, SHOWN_MESSAGES};
use super::speaker::Speaker;
use super::talk_message::TalkMessage;
use super::thread_part::ThreadPart;

/// The messages of `part`, in their order.
pub fn choose_shown(messages: &[TalkMessage], reader: Speaker, part: ThreadPart) -> Vec<&TalkMessage> {
    let mut length = 0;
    let mut shown: Vec<&TalkMessage> = messages
        .iter()
        .rev()
        .enumerate()
        .filter(|(age, message)| match part {
            ThreadPart::After(last_id) => message.id > last_id && message.speaker != reader,
            ThreadPart::Older => *age < SHOWN_MESSAGES,
            ThreadPart::Newest if message.speaker == Speaker::Owner => true,
            ThreadPart::Newest => {
                length += message.text.len();

                *age == 0 || (*age < SHOWN_MESSAGES && length <= SHOWN_LENGTH)
            }
        })
        .map(|(_, message)| message)
        .collect();
    shown.reverse();

    shown
}

#[cfg(test)]
mod tests {
    use super::choose_shown;
    use crate::work::talk::speaker::Speaker;
    use crate::work::talk::talk_message::TalkMessage;
    use crate::work::talk::thread_part::ThreadPart;

    fn message(id: i64, speaker: Speaker, length: usize) -> TalkMessage {
        TalkMessage {
            id,
            ..TalkMessage::new(1, speaker, "x".repeat(length))
        }
    }

    fn ids(messages: &[TalkMessage], part: ThreadPart) -> Vec<i64> {
        choose_shown(messages, Speaker::Builder, part)
            .iter()
            .map(|message| message.id)
            .collect()
    }

    #[test]
    fn keeps_the_owners_words_and_the_newest_of_a_long_thread() {
        let messages = [
            message(1, Speaker::Owner, 9000),
            message(2, Speaker::Reviewer, 5000),
            message(3, Speaker::Tester, 5000),
            message(4, Speaker::Reviewer, 2000),
        ];

        assert_eq!(ids(&messages, ThreadPart::Newest), [1, 3, 4]);
        assert_eq!(ids(&messages, ThreadPart::Older), [1, 2, 3, 4]);
        assert_eq!(ids(&[message(1, Speaker::Tester, 9000)], ThreadPart::Newest), [1]);
    }

    #[test]
    fn shows_only_what_the_others_said_since() {
        let messages = [
            message(1, Speaker::Reviewer, 1),
            message(2, Speaker::Builder, 1),
            message(3, Speaker::Reviewer, 1),
        ];

        assert_eq!(ids(&messages, ThreadPart::After(1)), [3]);
        assert!(ids(&messages, ThreadPart::After(3)).is_empty());
    }
}
