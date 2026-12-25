use serde::Deserialize;

use super::brief_question::BriefQuestion;
use super::company_brief::CompanyBrief;
use super::trim_blank_lines::trim_blank_lines;
use crate::floor_plan::split_frontmatter::split_frontmatter;

#[derive(Debug, Default, Deserialize)]
struct BriefFrontmatter {
    #[serde(default)]
    questions: Vec<BriefQuestion>,
    #[serde(default)]
    changes: Option<String>,
}

/// The brief a file's text holds, which may be one a person wrote without any frontmatter.
pub fn parse_company_brief(markdown: &str) -> Result<CompanyBrief, String> {
    let split = split_frontmatter(markdown)?;
    let frontmatter = match split.frontmatter {
        Some(value) if !value.is_null() => {
            serde_norway::from_value(value).map_err(|error| format!("its frontmatter is wrong: {error}"))?
        }
        _ => BriefFrontmatter::default(),
    };

    Ok(CompanyBrief {
        text: trim_blank_lines(split.body).to_owned(),
        questions: frontmatter.questions,
        changes: frontmatter.changes,
    })
}
