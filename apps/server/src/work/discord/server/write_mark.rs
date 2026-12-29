use super::constants::{MARK_END, MARK_MIDDLE, MARK_START, TOPIC_LIMIT};
use super::office_mark::OfficeMark;
use super::read_mark::read_mark;

/// The topic with the office's mark as its last line, in place of any mark it had. What the owner wrote
/// stays, cut short when the whole would be longer than Discord lets a topic be; the mark never is.
pub fn write_mark(topic: &str, mark: &OfficeMark) -> String {
    let line = format!("{MARK_START}{}{MARK_MIDDLE}{}{MARK_END}", mark.name, mark.id);
    let owners_lines: Vec<&str> = topic.lines().filter(|line| read_mark(line).is_none()).collect();
    let room = TOPIC_LIMIT.saturating_sub(line.chars().count() + 1);
    let owners: String = owners_lines.join("\n").trim_end().chars().take(room).collect();
    let owners = owners.trim_end();
    if owners.is_empty() {
        return line;
    }

    format!("{owners}\n{line}")
}

#[cfg(test)]
mod tests {
    use super::write_mark;
    use crate::work::discord::server::constants::{GENERAL_TOPIC, TOPIC_LIMIT};
    use crate::work::discord::server::office_mark::OfficeMark;
    use crate::work::discord::server::read_mark::read_mark;

    fn mark() -> OfficeMark {
        OfficeMark::new("Example Office", "aB3-_x9Z".to_owned())
    }

    #[test]
    fn puts_the_mark_after_the_owners_text() {
        let topic = write_mark(GENERAL_TOPIC, &mark());

        assert_eq!(
            topic,
            format!("{GENERAL_TOPIC}\nUsed by the office “Example Office” (aB3-_x9Z).")
        );
        assert_eq!(read_mark(&topic), Some(mark()));
        assert_eq!(
            write_mark("", &mark()),
            "Used by the office “Example Office” (aB3-_x9Z)."
        );
    }

    #[test]
    fn takes_the_place_of_an_older_mark() {
        let older = "Our corner.\nUsed by the office “Old name” (aB3-_x9Z).\nBe nice here.\n";

        assert_eq!(
            write_mark(older, &mark()),
            "Our corner.\nBe nice here.\nUsed by the office “Example Office” (aB3-_x9Z)."
        );
    }

    #[test]
    fn cuts_the_owners_text_and_never_the_mark() {
        let long = "ü".repeat(2000);
        let topic = write_mark(&long, &mark());

        assert_eq!(topic.chars().count(), TOPIC_LIMIT);
        assert!(topic.starts_with("üüü"));
        assert_eq!(read_mark(&topic), Some(mark()));

        let longest = OfficeMark::new(&"n".repeat(500), "aB3-_x9Z".to_owned());
        let topic = write_mark(&long, &longest);
        assert_eq!(topic.chars().count(), TOPIC_LIMIT);
        assert_eq!(read_mark(&topic), Some(longest));
    }
}
