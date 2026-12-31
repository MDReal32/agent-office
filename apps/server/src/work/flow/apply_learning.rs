use super::change_brain::change_brain;
use super::is_learned::is_learned;
use super::settle_rules::settle_rules;
use super::step_error::StepError;
use crate::work::brain::brain_section::BrainSection;
use crate::work::reports::brain_report::BrainReport;
use crate::work::repository::project_repository::ProjectRepository;
use crate::work::rules::rule_change::RuleChange;

/// Puts the project's rules in order and writes its first brain, unless somebody wrote one meanwhile.
/// Answers what became of the rules.
pub async fn apply_learning(repository: &ProjectRepository, report: BrainReport) -> Result<RuleChange, StepError> {
    if is_learned(repository) {
        return Ok(RuleChange::default());
    }
    let change = settle_rules(repository, report.rules).await?;
    change_brain(repository, "docs: add the project brain", |brain| {
        for (section, facts) in [
            (BrainSection::Vision, &report.vision),
            (BrainSection::Taste, &report.taste),
            (BrainSection::Architecture, &report.architecture),
            (BrainSection::Decisions, &report.decisions),
        ] {
            for fact in facts {
                brain.add_fact(section, &fact.text, fact.is_guess);
            }
        }
        for rule in &report.never_do_this {
            brain.add_rule(BrainSection::NeverDoThis, &rule.text, rule.is_guess);
        }
    })
    .await?;

    Ok(change)
}
