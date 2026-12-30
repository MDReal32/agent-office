use super::step_error::StepError;
use super::step_scope::StepScope;
use crate::work::rules::arrange_rules::arrange_rules;
use crate::work::rules::rule_change::RuleChange;
use crate::work::rules::rules_report::RulesReport;

/// Puts the project's own rules in order on the integration branch. A rule whose globs match no file
/// at all would never load again, so it stays as it is.
pub async fn settle_rules(step: &StepScope<'_>, mut report: RulesReport) -> Result<(), StepError> {
    let mut scoped = Vec::new();
    for rule in report.scoped {
        if match_files(step, &rule.paths).await {
            scoped.push(rule);
        }
    }
    let mut moved = Vec::new();
    for section in report.moved {
        if match_files(step, &section.paths).await {
            moved.push(section);
        }
    }
    report = RulesReport { scoped, moved };

    let mut done = RuleChange::default();
    step.repository
        .change_files("docs: load each rule with the files it is about", |root| {
            done = arrange_rules(root, &report);
            done.files.clone()
        })
        .await?;
    if !done.files.is_empty() {
        step.report_to_thread(&format!(
            "I put the project's rules in order. Rules files that now load only with the files they are about: {}. Sections of CLAUDE.md that are rules files of their own: {}. No rule was cut or changed.",
            done.scoped, done.moved
        ));
    }

    Ok(())
}

async fn match_files(step: &StepScope<'_>, globs: &[String]) -> bool {
    let hub = step.repository.hub();
    if globs.is_empty() {
        return true;
    }
    if globs.iter().any(|glob| glob.trim().is_empty()) {
        return false;
    }
    for glob in globs {
        let found = step
            .repository
            .git(&["ls-files", "--", &format!(":(glob){glob}")], &hub)
            .await;
        if found.is_ok_and(|files| !files.trim().is_empty()) {
            return true;
        }
    }

    false
}
