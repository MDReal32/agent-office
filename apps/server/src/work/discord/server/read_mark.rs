use super::constants::{MARK_END, MARK_MIDDLE, MARK_START};
use super::office_mark::OfficeMark;

/// The mark an office left in a channel's topic, on a line of its own among the owner's. The last one
/// counts.
pub fn read_mark(topic: &str) -> Option<OfficeMark> {
    topic.lines().rev().find_map(|line| {
        let inside = line.trim().strip_prefix(MARK_START)?.strip_suffix(MARK_END)?;
        let (name, id) = inside.rsplit_once(MARK_MIDDLE)?;

        (!id.is_empty()).then(|| OfficeMark {
            name: name.to_owned(),
            id: id.to_owned(),
        })
    })
}

#[cfg(test)]
mod tests {
    use super::read_mark;
    use crate::work::discord::server::office_mark::OfficeMark;

    fn mark(name: &str, id: &str) -> Option<OfficeMark> {
        Some(OfficeMark {
            name: name.to_owned(),
            id: id.to_owned(),
        })
    }

    #[test]
    fn reads_the_mark_alone_and_among_the_owners_lines() {
        assert_eq!(
            read_mark("Used by the office “Shop” (aB3-_x9Z)."),
            mark("Shop", "aB3-_x9Z")
        );
        assert_eq!(
            read_mark("Our corner.\nUsed by the office “Shop” (aB3-_x9Z).\nBe nice here."),
            mark("Shop", "aB3-_x9Z")
        );
        assert_eq!(
            read_mark("Used by the office “Old” (first).\nUsed by the office “A ” (quote)” (second)."),
            mark("A ” (quote)", "second")
        );
    }

    #[test]
    fn finds_nothing_in_a_topic_without_a_whole_mark() {
        assert_eq!(read_mark(""), None);
        assert_eq!(read_mark("Used by the office “Shop” ()."), None);
        assert_eq!(read_mark("Used by the office “Shop” (aB3-_x9Z)"), None);
        assert_eq!(read_mark("They said: Used by the office “Shop” (aB3-_x9Z)."), None);
    }
}
