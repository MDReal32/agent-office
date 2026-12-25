use serde::Serialize;

use super::brief_question::BriefQuestion;
use super::company_brief::CompanyBrief;
use super::trim_blank_lines::trim_blank_lines;

#[derive(Debug, Serialize)]
struct BriefFrontmatter<'a> {
    questions: &'a [BriefQuestion],
    changes: &'a Option<String>,
}

/// The brief as its file holds it: its questions and last changes above, its text below.
pub fn format_company_brief(brief: &CompanyBrief) -> Result<String, serde_norway::Error> {
    let frontmatter = serde_norway::to_string(&BriefFrontmatter {
        questions: &brief.questions,
        changes: &brief.changes,
    })?;

    Ok(format!("---\n{frontmatter}---\n\n{}\n", trim_blank_lines(&brief.text)))
}

#[cfg(test)]
mod tests {
    use super::format_company_brief;
    use crate::brief::brief_question::BriefQuestion;
    use crate::brief::company_brief::CompanyBrief;
    use crate::brief::parse_company_brief::parse_company_brief;

    #[test]
    fn is_read_back_as_it_was_written() {
        let brief = CompanyBrief {
            text: "# What we do\n\n---\n\nWe sell: tea.".to_owned(),
            questions: vec![BriefQuestion {
                question: "Who pays: the shop or the guest?".to_owned(),
                why: "It decides the prices.\n---\nAll of them.".to_owned(),
                guess: "The shop".to_owned(),
                answer: Some("# Both".to_owned()),
            }],
            changes: Some("Prices are new.".to_owned()),
        };

        let written = format_company_brief(&brief).unwrap();

        assert_eq!(parse_company_brief(&written).unwrap(), brief);
    }

    #[test]
    fn takes_a_file_a_person_wrote_without_frontmatter() {
        let brief = parse_company_brief("# Tea shop\n").unwrap();

        assert_eq!(brief.text, "# Tea shop");
        assert!(brief.questions.is_empty());
    }
}
