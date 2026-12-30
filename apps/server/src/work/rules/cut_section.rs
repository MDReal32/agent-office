/// A document without the section that begins with the line `heading`, and that section. Nothing when
/// the line isn't there exactly once, or a tool keeps that part of the document up to date itself.
pub fn cut_section(text: &str, heading: &str) -> Option<(String, String)> {
    let heading = heading.trim();
    let level = level_of(heading).filter(|&level| level > 1)?;
    let mut fence = None;
    let mut is_managed = false;
    let mut at = 0;
    let mut start = None;
    let mut end = None;
    for line in text.split_inclusive('\n') {
        let trimmed = line.trim();
        if let Some(mark) = ["```", "~~~"].into_iter().find(|mark| trimmed.starts_with(mark)) {
            match fence {
                None => fence = Some(mark),
                Some(open) if open == mark => fence = None,
                Some(_) => {}
            }
        } else if fence.is_none() {
            if start.is_some() && end.is_none() && level_of(line).is_some_and(|other| other <= level) {
                end = Some(at);
            }
            if trimmed.starts_with("<!--") {
                let comment = trimmed.to_lowercase();
                if comment.contains("start") || comment.contains("begin") {
                    is_managed = true;
                } else if comment.contains("end") {
                    is_managed = false;
                }
            }
            if line.trim_end() == heading {
                if start.is_some() || is_managed {
                    return None;
                }
                start = Some(at);
            }
        }
        at += line.len();
    }
    let start = start?;
    let end = end.unwrap_or(text.len());
    let section = &text[start..end];
    if section.contains("<!--") {
        return None;
    }

    Some((format!("{}{}", &text[..start], &text[end..]), section.to_owned()))
}

fn level_of(line: &str) -> Option<usize> {
    let level = line.chars().take_while(|&letter| letter == '#').count();

    ((1..=6).contains(&level) && line[level..].starts_with(' ')).then_some(level)
}

#[cfg(test)]
mod tests {
    use super::cut_section;

    const TEXT: &str = "# Shop\n\nA shop.\n\n## Git\n\nSmall commits.\n\n```sh\n## no heading\n```\n\n### Branches\n\nOne each.\n\n## Style\n\nShort.\n";

    #[test]
    fn takes_a_section_with_all_below_it_and_loses_nothing() {
        let (rest, section) = cut_section(TEXT, "## Git").unwrap();

        assert_eq!(rest, "# Shop\n\nA shop.\n\n## Style\n\nShort.\n");
        assert!(section.starts_with("## Git\n\nSmall commits."));
        assert!(section.ends_with("### Branches\n\nOne each.\n\n"));
        assert_eq!(rest.len() + section.len(), TEXT.len());
    }

    #[test]
    fn leaves_what_is_unclear_or_kept_by_a_tool() {
        assert_eq!(cut_section(TEXT, "# Shop"), None);
        assert_eq!(cut_section(TEXT, "## no heading"), None);
        assert_eq!(cut_section("## Git\na\n## Git\nb\n", "## Git"), None);
        let managed =
            "<!-- nx configuration start-->\n## Nx\n\nUse it.\n<!-- nx configuration end-->\n## Git\n\nSmall.\n";
        assert_eq!(cut_section(managed, "## Nx"), None);
        assert!(cut_section(managed, "## Git").is_some());
    }
}
