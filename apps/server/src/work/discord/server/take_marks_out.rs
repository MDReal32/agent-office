use super::read_mark::read_mark;

/// The topic without any office's mark, with what the owner wrote as it was.
pub fn take_marks_out(topic: &str) -> String {
    let owners_lines: Vec<&str> = topic.lines().filter(|line| read_mark(line).is_none()).collect();

    owners_lines.join("\n").trim_end().to_owned()
}

#[cfg(test)]
mod tests {
    use super::take_marks_out;
    use crate::work::discord::server::constants::GENERAL_TOPIC;

    #[test]
    fn keeps_only_the_owners_lines() {
        let marked = format!("{GENERAL_TOPIC}\nUsed by the office “Blog office” (other-id).");

        assert_eq!(take_marks_out(&marked), GENERAL_TOPIC);
        assert_eq!(
            take_marks_out("Our corner.\nUsed by the office “Old” (first).\nBe nice here.\n"),
            "Our corner.\nBe nice here."
        );
        assert_eq!(take_marks_out("Used by the office “Old” (first)."), "");
    }
}
