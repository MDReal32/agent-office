use super::company_brief::CompanyBrief;
use super::describe_project_history::describe_project_history;
use super::project_history::ProjectHistory;
use super::research_finding::ResearchFinding;
use crate::company::company_facts::CompanyFacts;
use crate::roster::describe_company::describe_company;

/// A step's task and what the office gives it to read: where the company is, each repository's history, the
/// brief there is with the founders' answers, and what the web said once that is known.
pub fn build_brief_prompt(
    task: &str,
    company: &CompanyFacts,
    histories: &[ProjectHistory],
    brief: Option<&CompanyBrief>,
    findings: Option<&[ResearchFinding]>,
) -> Result<String, serde_json::Error> {
    let mut parts = vec![
        task.to_owned(),
        format!("What the office could tell by itself: {}", describe_company(company)),
    ];
    parts.extend(histories.iter().flat_map(describe_project_history));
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
