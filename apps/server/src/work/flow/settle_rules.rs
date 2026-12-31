use super::step_error::StepError;
use crate::work::repository::project_repository::ProjectRepository;
use crate::work::rules::arrange_rules::arrange_rules;
use crate::work::rules::rule_change::RuleChange;
use crate::work::rules::rules_report::RulesReport;

/// Puts the project's own rules in order on the integration branch. A rule whose globs match no file
/// at all would never load again, so it stays as it is.
pub async fn settle_rules(repository: &ProjectRepository, mut report: RulesReport) -> Result<RuleChange, StepError> {
    let mut scoped = Vec::new();
    for rule in report.scoped {
        if match_files(repository, &rule.paths).await {
            scoped.push(rule);
        }
    }
    let mut moved = Vec::new();
    for section in report.moved {
        if match_files(repository, &section.paths).await {
            moved.push(section);
        }
    }
    report = RulesReport { scoped, moved };

    let mut done = RuleChange::default();
    repository
        .change_files("docs: load each rule with the files it is about", |root| {
            done = arrange_rules(root, &report);
            done.files.clone()
        })
        .await?;

    Ok(done)
}

async fn match_files(repository: &ProjectRepository, globs: &[String]) -> bool {
    let hub = repository.hub();
    if globs.is_empty() {
        return true;
    }
    if globs.iter().any(|glob| glob.trim().is_empty()) {
        return false;
    }
    for glob in globs {
        let found = repository
            .git(&["ls-files", "--", &format!(":(glob){glob}")], &hub)
            .await;
        if found.is_ok_and(|files| !files.trim().is_empty()) {
            return true;
        }
    }

    false
}
