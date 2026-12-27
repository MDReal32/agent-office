use serde_norway::Value;

use super::quote_plain_values::quote_plain_values;
use super::split_markdown::SplitMarkdown;

const FENCE: &str = "---";

/// Splits off the YAML between a markdown file's opening `---` line and the next line that is only
/// `---`, as `^---\r?\n([\s\S]*?)\r?\n---(?:\r?\n|$)` matches it, or answers why that YAML can't be
/// read.
pub fn split_frontmatter(markdown: &str) -> Result<SplitMarkdown<'_>, String> {
    let no_frontmatter = SplitMarkdown {
        frontmatter: None,
        body: markdown,
    };
    let Some(rest) = markdown
        .strip_prefix("---\r\n")
        .or_else(|| markdown.strip_prefix("---\n"))
    else {
        return Ok(no_frontmatter);
    };
    let opening_length = markdown.len() - rest.len();

    for (newline, _) in rest.match_indices('\n') {
        let after_fence = &rest[newline + 1..];
        let Some(after) = after_fence.strip_prefix(FENCE) else {
            continue;
        };
        let line_end = if after.is_empty() {
            Some(0)
        } else if after.starts_with("\r\n") {
            Some(2)
        } else if after.starts_with('\n') {
            Some(1)
        } else {
            None
        };
        let Some(line_end) = line_end else {
            continue;
        };
        let yaml = rest[..newline].strip_suffix('\r').unwrap_or(&rest[..newline]);
        let frontmatter: Value = serde_norway::from_str(yaml)
            .or_else(|error| serde_norway::from_str(&quote_plain_values(yaml)).map_err(|_| error))
            .map_err(|error| format!("its frontmatter is not valid YAML: {error}"))?;
        let body_start = opening_length + newline + 1 + FENCE.len() + line_end;

        return Ok(SplitMarkdown {
            frontmatter: Some(frontmatter),
            body: &markdown[body_start..],
        });
    }

    Ok(no_frontmatter)
}

#[cfg(test)]
mod tests {
    use super::split_frontmatter;

    #[test]
    fn splits_the_yaml_from_the_text_after_it() {
        let split = split_frontmatter("---\nname: qa\n---\n\nYou test.\n").unwrap();

        assert_eq!(split.frontmatter.unwrap()["name"].as_str(), Some("qa"));
        assert_eq!(split.body, "\nYou test.\n");
    }

    #[test]
    fn reads_windows_line_endings_and_a_fence_at_the_end() {
        let split = split_frontmatter("---\r\nname: qa\r\n---").unwrap();

        assert_eq!(split.frontmatter.unwrap()["name"].as_str(), Some("qa"));
        assert_eq!(split.body, "");
    }

    #[test]
    fn reads_a_description_with_a_colon_as_claude_code_does() {
        let split = split_frontmatter("---\nname: qa\ndescription: Sees all: pages, texts\n---\n").unwrap();

        assert_eq!(
            split.frontmatter.unwrap()["description"].as_str(),
            Some("Sees all: pages, texts")
        );
        assert!(split_frontmatter("---\nname: [\n---\n").is_err());
    }

    #[test]
    fn finds_none_without_an_opening_or_a_closing_fence() {
        assert_eq!(split_frontmatter("You test.\n").unwrap().frontmatter, None);
        assert_eq!(split_frontmatter("---\nname: qa\n---x\n").unwrap().frontmatter, None);
    }
}
