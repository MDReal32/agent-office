use super::step_brief::StepBrief;
use crate::work::brain::project_brain::ProjectBrain;
use crate::work::repository::constants::{CLONE_BASE_BRANCH, CLONE_INTEGRATION_BRANCH};
use crate::work::talk::describe_open_question::describe_open_question;
use crate::work::tasks::task_phase::TaskPhase;

/// The whole brief of a step, for an agent that knows nothing of it yet.
pub fn build_step_prompt(brief: &StepBrief<'_>) -> String {
    let mut parts = match brief.task.phase {
        TaskPhase::Learn => vec![format!(
            "Gather the first project brain of `{}` from the repository in this folder.",
            brief.project
        )],
        TaskPhase::Plan => plan_parts(brief),
        TaskPhase::Build | TaskPhase::Fix => build_parts(brief),
        TaskPhase::Review => review_parts(brief),
        TaskPhase::TestLocally | TaskPhase::TestAlpha | TaskPhase::TestMobile => test_parts(brief),
    };
    parts.extend(describe_progress(brief));
    parts.extend(describe_thread(brief));

    parts.join("\n\n")
}

/// What an agent that already knows its step is told when it goes on with it.
pub fn build_resume_prompt(brief: &StepBrief<'_>) -> String {
    let mut parts = vec![if brief.question.is_some() {
        "You are back at your step, with your question still open. Look at the state of your folder and go on where you left off.".to_owned()
    } else if brief.task.feedback.is_empty() {
        "The office stopped you and starts you again now. Look at the state of your folder, go on where you left off, and finish your step.".to_owned()
    } else {
        "The office can't take your work yet. Put right what follows, then end with the whole answer again.".to_owned()
    }];
    parts.extend(describe_progress(brief));
    parts.extend(describe_rules(brief));
    parts.extend(describe_thread(brief));

    parts.join("\n\n")
}

/// A builder that goes on may not have seen the rules its own rejection added.
fn describe_rules(brief: &StepBrief<'_>) -> Option<String> {
    if !brief.task.phase.is_building() {
        return None;
    }
    let rules: Vec<String> = ProjectBrain::read(brief.brain)
        .rules()
        .iter()
        .map(|rule| format!("{}: {}", rule.id, rule.text))
        .collect();

    list("The rules as they are now, to check your work against", &rules)
}

fn plan_parts(brief: &StepBrief<'_>) -> Vec<String> {
    let mut parts = vec![
        format!("Plan this feature of `{}`. The owner wrote:", brief.project),
        quote(&brief.feature.request),
        format!(
            "Write `plan_line` in the language of the owner's words above, whatever languages the app and the project use; only if those words don't show one, in {}. Everything else is in English.",
            brief.owner_language
        ),
    ];
    if let Some(company) = brief.company_brief {
        parts.push(section("The company", company));
    }
    parts.push(section("The project brain", brief.brain));

    parts
}

fn build_parts(brief: &StepBrief<'_>) -> Vec<String> {
    let mut parts = vec![
        format!("Your task: {}", brief.task.title),
        brief.task.description.clone(),
    ];
    parts.extend(list("Done means", &brief.task.acceptance));
    if !brief.feature.description.is_empty() {
        parts.push(section("The feature it is part of", &brief.feature.description));
    }
    if !brief.conflicts.is_empty() {
        parts.push(format!(
            "The owner's branch, `{CLONE_BASE_BRANCH}` here, moved on and conflicts with the office's work in {}. Merge `{CLONE_BASE_BRANCH}` into your branch first and settle those conflicts so that both sides' intent is kept.",
            brief.conflicts.join(", ")
        ));
    }
    if let Some(app) = &brief.config.app {
        parts.push(format!(
            "To use the app yourself: {}{}",
            app.start,
            opens_at(app.url.as_deref())
        ));
    }
    parts.push(format!(
        "Your change is everything on your branch that `{CLONE_INTEGRATION_BRANCH}` doesn't have. Only that is reviewed."
    ));
    parts.push(section("The project brain", brief.brain));

    parts
}

fn review_parts(brief: &StepBrief<'_>) -> Vec<String> {
    let mut parts = vec![
        format!(
            "Review the change on your branch: `git log {CLONE_INTEGRATION_BRANCH}..HEAD` and `git diff {CLONE_INTEGRATION_BRANCH}...HEAD`. Its task was: {}",
            brief.task.title
        ),
        brief.task.description.clone(),
    ];
    parts.extend(list("Done means", &brief.task.acceptance));
    parts.push(section("The feature it is part of", &brief.feature.description));
    parts.push(section("The project brain", brief.brain));

    parts
}

fn test_parts(brief: &StepBrief<'_>) -> Vec<String> {
    let how = match brief.task.phase {
        TaskPhase::TestAlpha => brief.config.alpha.as_ref().map(|alpha| {
            format!(
                "Test it on alpha, the deployed app at {}. Don't start the app here. End-to-end tests you add run against the local app as the project's others do; run them only if that is quick.",
                alpha.url
            )
        }),
        TaskPhase::TestMobile => brief.config.mobile.as_ref().map(|mobile| {
            format!(
                "Test it in the mobile app, on the phone or simulator your tools show. How to get the app: {}",
                mobile.start
            )
        }),
        _ => brief.config.app.as_ref().map(|app| {
            format!(
                "Test it in the app on this machine. How to start it: {}{}",
                app.start,
                opens_at(app.url.as_deref())
            )
        }),
    };
    let mut parts = vec![format!(
        "Test this feature of `{}`: {}",
        brief.project, brief.feature.title
    )];
    parts.extend(how);
    parts.push(section("What it does", &brief.feature.description));

    parts
}

/// What was done, tried and sent back before.
fn describe_progress(brief: &StepBrief<'_>) -> Vec<String> {
    let mut parts = Vec::new();
    if let Some(note) = &brief.task.note {
        parts.push(section(
            "The note left when this step was stopped",
            &format!(
                "Done: {}\nNext: {}\nTried and failed: {}",
                note.done, note.next, note.failed_attempts
            ),
        ));
    }
    parts.extend(list(
        if brief.task.phase.is_test() {
            "From an earlier test, to look at again"
        } else {
            "Sent back, to put right"
        },
        &brief.task.feedback,
    ));

    parts
}

/// What the colleagues and the owner said, last, so it is the freshest.
fn describe_thread(brief: &StepBrief<'_>) -> Vec<String> {
    let mut parts = Vec::new();
    if let Some(thread) = brief.thread {
        parts.push(section(
            "The feature's thread so far. What the owner wrote in it is settled",
            thread,
        ));
    }
    if let Some(question) = brief.question {
        parts.push(section("Your open question", &describe_open_question(question)));
    }

    parts
}

fn section(title: &str, text: &str) -> String {
    format!("## {title}\n\n{}", text.trim())
}

fn quote(text: &str) -> String {
    text.lines()
        .map(|line| format!("> {line}"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn list(title: &str, points: &[String]) -> Option<String> {
    if points.is_empty() {
        return None;
    }
    let points: Vec<String> = points.iter().map(|point| format!("- {point}")).collect();

    Some(section(title, &points.join("\n")))
}

fn opens_at(url: Option<&str>) -> String {
    url.map(|url| format!(" It opens at {url}")).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::{build_resume_prompt, build_step_prompt};
    use crate::work::prompts::step_brief::StepBrief;
    use crate::work::tasks::feature::Feature;
    use crate::work::tasks::task_kind::TaskKind;
    use crate::work::tasks::task_phase::TaskPhase;
    use crate::work::tasks::work_task::WorkTask;
    use crate::workspace::app_config::AppConfig;
    use crate::workspace::project_config::ProjectConfig;

    fn write(phase: TaskPhase, build: fn(&StepBrief<'_>) -> String) -> String {
        let feature = Feature {
            description: "People keep things for later.".to_owned(),
            ..Feature::new("shop", "add a wish list")
        };
        let task = WorkTask {
            phase,
            description: "Use the drawer component.".to_owned(),
            feedback: vec!["The list is empty after a reload.".to_owned()],
            ..WorkTask::new(1, "shop", TaskKind::Build, "Show the list")
        };
        let config = ProjectConfig {
            app: Some(AppConfig {
                start: "yarn start".to_owned(),
                url: Some("http://localhost:4000".to_owned()),
            }),
            ..ProjectConfig::default()
        };

        build(&StepBrief {
            task: &task,
            feature: &feature,
            config: &config,
            project: "shop",
            brain: "- R1: Never show an empty page.",
            company_brief: None,
            owner_language: "English",
            conflicts: &[],
            thread: Some("- owner: Keep it simple."),
            question: None,
        })
    }

    #[test]
    fn tells_the_tester_what_the_feature_does_and_nothing_of_how_it_was_built() {
        let prompt = write(TaskPhase::TestLocally, build_step_prompt);

        assert!(prompt.contains("People keep things for later."));
        assert!(prompt.contains("yarn start It opens at http://localhost:4000"));
        assert!(!prompt.contains("drawer"));
        assert!(!prompt.contains("R1"));
    }

    #[test]
    fn gives_a_builder_the_rules_even_when_it_goes_on_with_the_rest_already_known() {
        let fresh = write(TaskPhase::Fix, build_step_prompt);
        assert!(fresh.contains("R1: Never show an empty page."));
        assert!(fresh.contains("- The list is empty after a reload."));

        let resumed = write(TaskPhase::Fix, build_resume_prompt);
        assert!(resumed.contains("- R1: Never show an empty page."));
        assert!(!resumed.contains("Use the drawer component."));
        assert!(resumed.contains("- The list is empty after a reload."));
        assert!(resumed.ends_with("- owner: Keep it simple."));
    }
}
