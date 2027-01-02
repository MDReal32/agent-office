use super::company_brief::CompanyBrief;
use super::constants::OFFICE_ASSUMPTIONS;
use super::project_history::ProjectHistory;
use super::research_finding::ResearchFinding;
use crate::company::company_facts::CompanyFacts;
use crate::roster::describe_company::describe_company;

/// A step's task and what the office gives it to read: where the company is, the project's history, the
/// brief there is with the founders' answers, and what the web said once that is known.
pub fn build_brief_prompt(
    task: &str,
    company: &CompanyFacts,
    history: &ProjectHistory,
    brief: Option<&CompanyBrief>,
    findings: Option<&[ResearchFinding]>,
) -> Result<String, serde_json::Error> {
    let mut parts = vec![
        task.to_owned(),
        format!("{OFFICE_ASSUMPTIONS} {}", describe_company(company)),
    ];
    for (tag, name, text) in [
        ("repository", "The repository on GitHub", &history.repository),
        ("commits", "Its newest commits", &history.commits),
        ("issues", "Its open issues", &history.issues),
    ] {
        parts.push(match text {
            Some(text) => format!("{name}:\n<{tag}>\n{text}\n</{tag}>"),
            None => format!("{name}: not known."),
        });
    }
    if let Some(brief) = brief {
        parts.push(format!(
            "The company brief there is:\n<company-brief>\n{}\n</company-brief>",
            brief.text
        ));
        parts.push(format!(
            "What it asked, with the founders' answers, where null is not answered yet:\n<questions>\n{}\n</questions>",
            serde_json::to_string_pretty(&brief.questions)?
        ));
    }
    if let Some(findings) = findings {
        parts.push(format!(
            "What the research on the web found:\n<findings>\n{}\n</findings>",
            serde_json::to_string_pretty(findings)?
        ));
    }

    Ok(parts.join("\n\n"))
}
