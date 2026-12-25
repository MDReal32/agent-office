use super::note_kind::NoteKind;
use super::owner_note::OwnerNote;
use super::sending_moment::SendingMoment;

/// The notes that may go out now, all in one message, in the order it tells them.
pub fn choose_notes(mut notes: Vec<OwnerNote>, moment: SendingMoment) -> Vec<OwnerNote> {
    if moment.is_talking {
        return Vec::new();
    }
    notes.retain(|note| match note.kind {
        NoteKind::Reply => true,
        NoteKind::Question | NoteKind::Release => !moment.is_quiet_time,
        NoteKind::News => {
            !moment.is_quiet_time
                && moment
                    .last_news
                    .is_none_or(|last| moment.now - last >= moment.news_wait)
        }
    });
    notes.sort_by_key(|note| (note.kind, note.id));

    notes
}

#[cfg(test)]
mod tests {
    use super::choose_notes;
    use crate::work::owner::owner_note::OwnerNote;
    use crate::work::owner::sending_moment::SendingMoment;

    const MOMENT: SendingMoment = SendingMoment {
        now: 10_000,
        is_quiet_time: false,
        is_talking: false,
        last_news: None,
        news_wait: 3600,
    };

    fn choose(moment: SendingMoment) -> Vec<String> {
        let notes = vec![
            OwnerNote::news("a", "news"),
            OwnerNote::release("b", "release"),
            OwnerNote::question("c", "question"),
            OwnerNote::reply("reply"),
        ];

        choose_notes(notes, moment).into_iter().map(|note| note.text).collect()
    }

    #[test]
    fn puts_everything_that_may_go_into_one_message() {
        assert_eq!(choose(MOMENT), ["reply", "question", "release", "news"]);
    }

    #[test]
    fn sends_news_once_an_hour() {
        let moment = |last| SendingMoment {
            last_news: Some(last),
            ..MOMENT
        };

        assert_eq!(choose(moment(6_401)), ["reply", "question", "release"]);
        assert_eq!(choose(moment(6_400)).len(), 4);
    }

    #[test]
    fn only_answers_at_night_and_never_interrupts() {
        assert_eq!(
            choose(SendingMoment {
                is_quiet_time: true,
                ..MOMENT
            }),
            ["reply"]
        );
        assert!(
            choose(SendingMoment {
                is_talking: true,
                ..MOMENT
            })
            .is_empty()
        );
    }
}
