use super::change_brain::change_brain;
use super::is_learned::is_learned;
use super::settle_rules::settle_rules;
use super::step_error::StepError;
use super::step_scope::StepScope;
use crate::work::brain::brain_section::BrainSection;
use crate::work::reports::brain_report::BrainReport;
use crate::work::tasks::task_phase::TaskPhase;

/// Puts the project's rules in order and writes its first brain, unless somebody wrote one meanwhile.
pub async fn settle_learning(step: &StepScope<'_>) -> Result<(), StepError> {
    let report: BrainReport = step.read_report()?;
    if !is_learned(step.repository) {
        settle_rules(step, report.rules).await?;
        change_brain(step.repository, "docs: add the project brain", |brain| {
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
    }
    step.tools
        .change_running(step.task.id, |task| task.enter(TaskPhase::Plan))?;

    Ok(())
}
