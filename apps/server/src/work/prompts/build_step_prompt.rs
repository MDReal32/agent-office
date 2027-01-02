use super::build_learning_prompt::build_learning_prompt;
use super::constants::BUILD_PROMPT_OPENING;
use super::step_brief::StepBrief;
use crate::work::ports::constants::PORTS_PER_STEP;
use crate::work::repository::constants::{CLONE_BASE_BRANCH, CLONE_INTEGRATION_BRANCH};
use crate::work::talk::describe_open_question::describe_open_question;
use crate::work::tasks::task_phase::TaskPhase;
use crate::workspace::app_config::AppConfig;

/// The whole brief of a step, for an agent that knows nothing of it yet.
pub fn build_step_prompt(brief: &StepBrief<'_>) -> String {
    let mut parts = match brief.task.phase {
        TaskPhase::Learn => vec![build_learning_prompt(brief.project, false, brief.unscoped_rules)],
        TaskPhase::Plan => plan_parts(brief),
        TaskPhase::Build | TaskPhase::Fix => build_parts(brief),
        TaskPhase::Review => review_parts(brief),
        TaskPhase::TestLocally | TaskPhase::TestAlpha | TaskPhase::TestMobile => test_parts(brief),
    };
    parts.extend(describe_progress(brief));
    parts.extend(describe_thread(brief));

    parts.join("\n\n")
}

fn plan_parts(brief: &StepBrief<'_>) -> Vec<String> {
    let mut parts = vec![
        format!("Plan this feature of `{}`. The owner wrote:", brief.project),
        quote(&brief.feature.request),
        format!(
            "Write `plan_line` in the language the owner's words above are written in: English words get an English line. The languages of the app, the project and the people around it don't matter. Only if the words are in no language, such as a bare link, write it in {}. Everything else is in English.",
            brief.owner_language
        ),
    ];
    if let Some(company) = brief.company_brief {
        parts.push(section("The company", company));
    }
    if !brief.roles.is_empty() {
        let roles: Vec<String> = brief
            .roles
            .iter()
            .map(|role| format!("- `{}`: {}", role.id, role.description.trim()))
            .collect();
        parts.push(section(
            "The roles you give the tasks to",
            &format!(
                "{}\n\nGive each task to the one whose job it is, in `agent`. Split the work so that no task needs two of them. The office's own reviewer and tester check what they do.",
                roles.join("\n")
            ),
        ));
    }
    parts.extend(brief.code_pages.map(|pages| section("Pages of the code", pages)));
    parts.push(section("The project brain", brief.brain));

    parts
}

fn build_parts(brief: &StepBrief<'_>) -> Vec<String> {
    let mut parts = vec![
        format!("{BUILD_PROMPT_OPENING} {}", brief.task.title),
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
            "To use the app yourself: {} {}",
            describe_app(app),
            describe_ports(brief.first_port)
        ));
    }
    parts.push(format!(
        "Your change is everything on your branch that `{CLONE_INTEGRATION_BRANCH}` doesn't have. Only that is reviewed."
    ));
    parts.extend(brief.code_pages.map(|pages| section("Pages of the code", pages)));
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
    parts.extend(list(
        "The builder couldn't check these. Check what you can, and answer the rest in `still_unchecked`",
        &brief.task.unchecked,
    ));
    parts.push(section("The feature it is part of", &brief.feature.description));
    if brief.config.app.is_some() {
        parts.push(describe_ports(brief.first_port));
    }
    parts.extend(brief.code_pages.map(|pages| section("Pages of the code", pages)));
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
                "Test it in the app on this machine. How to start it: {} {}",
                describe_app(app),
                describe_ports(brief.first_port)
            )
        }),
    };
    let mut parts = vec![format!(
        "Test this feature of `{}`: {}",
        brief.project, brief.feature.title
    )];
    parts.extend(how);
    parts.push(section("What it does", &brief.feature.description));
    parts.extend(list(
        "Your colleagues found this in your tests. Put right what still is so",
        &brief.task.acceptance,
    ));
    parts.extend(list(
        "Nobody has checked these yet. Try what you can, and name the rest in `not_verified`",
        &brief.feature.unchecked,
    ));

    parts
}

/// What was done, tried and sent back before.
fn describe_progress(brief: &StepBrief<'_>) -> Vec<String> {
    let mut parts = Vec::new();
    if let Some(history) = brief.history {
        parts.push(section("What was done before you", history));
    }
    if brief.task.had_last_try {
        parts.push(
            "This is the last try before the owner has to look at it. The ones before went wrong, so go another way than they did.".to_owned(),
        );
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

fn describe_app(app: &AppConfig) -> String {
    let start = app.start.trim();
    let end = if start.ends_with('.') { "" } else { "." };
    let place = app
        .url
        .as_ref()
        .map(|url| format!(" It opens at `{url}`."))
        .unwrap_or_default();

    format!("{start}{end}{place}")
}

fn describe_ports(first: u16) -> String {
    let last = first + PORTS_PER_STEP - 1;

    format!(
        "Ports {first} to {last} are yours alone, and `PORT` is set to one of them for every command you run. A command of yours can't set a variable itself: leave out a `NAME=value` in front, and let a server or a test you write read `PORT`, or take any free port. Start every server on one of them, also where the project names another port, and open it there: other agents run their own copies at the same time, and what answers on another port isn't your work. Only when a server can't be told its port, use the one it has, if nothing listens there yet, and say so in your note."
    )
}

#[cfg(test)]
mod tests {
    use super::build_step_prompt;
    use crate::work::prompts::constants::BUILD_PROMPT_OPENING;
    use crate::work::prompts::step_brief::StepBrief;
    use crate::work::tasks::feature::Feature;
    use crate::work::tasks::task_kind::TaskKind;
    use crate::work::tasks::task_phase::TaskPhase;
    use crate::work::tasks::work_task::WorkTask;
    use crate::workspace::app_config::AppConfig;
    use crate::workspace::project_config::ProjectConfig;

    const CODE_PAGES: &str = "Open only the pages your task needs.\n\n- `docs/code/list.md`: How the wish list is kept.\n- `docs/code/drawer.md`: The drawer component (warning: it has no summary line)";

    fn write(phase: TaskPhase) -> String {
        write_with_pages(phase, Some(CODE_PAGES))
    }

    fn write_with_pages(phase: TaskPhase, code_pages: Option<&str>) -> String {
        let feature = Feature {
            description: "People keep things for later.".to_owned(),
            unchecked: vec!["A long list on a phone.".to_owned()],
            ..Feature::new("shop", "add a wish list")
        };
        let task = WorkTask {
            phase,
            description: "Use the drawer component.".to_owned(),
            unchecked: vec!["The build wasn't run.".to_owned()],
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

        build_step_prompt(&StepBrief {
            task: &task,
            feature: &feature,
            config: &config,
            first_port: 20_010,
            project: "shop",
            roles: &[],
            unscoped_rules: &[],
            code_pages,
            brain: "- R1: Never show an empty page.",
            company_brief: None,
            owner_language: "English",
            conflicts: &[],
            thread: Some("- owner: Keep it simple."),
            question: None,
            history: Some("### Run 1, building: finished"),
        })
    }

    #[test]
    fn tells_the_tester_what_the_feature_does_and_nothing_of_how_it_was_built() {
        let prompt = write(TaskPhase::TestLocally);

        assert!(prompt.contains("People keep things for later."));
        assert!(prompt.contains(
            "yarn start. It opens at `http://localhost:4000`. Ports 20010 to 20019 are yours alone, and `PORT` is set"
        ));
        assert!(prompt.contains("in `not_verified`\n\n- A long list on a phone."));
        assert!(!prompt.contains("drawer"));
        assert!(!prompt.contains("R1"));
    }

    #[test]
    fn hands_the_reviewer_what_the_builder_could_not_check() {
        assert!(write(TaskPhase::Review).contains("in `still_unchecked`\n\n- The build wasn't run."));
        assert!(!write(TaskPhase::TestLocally).contains("The build wasn't run."));
    }

    #[test]
    fn gives_a_builder_the_rules_what_was_sent_back_and_what_was_done_before() {
        let prompt = write(TaskPhase::Fix);

        assert!(prompt.contains("R1: Never show an empty page."));
        let before = prompt.find("### Run 1").unwrap();
        let sent_back = prompt.find("- The list is empty after a reload.").unwrap();
        assert!(before < sent_back);
        assert!(prompt.ends_with("- owner: Keep it simple."));
    }

    #[test]
    fn opens_only_a_builder_brief_with_the_words_its_transcripts_are_told_apart_by() {
        assert!(write(TaskPhase::Build).starts_with(&format!("{BUILD_PROMPT_OPENING} Show the list\n\n")));
        assert!(write(TaskPhase::Fix).starts_with(BUILD_PROMPT_OPENING));
        for phase in [
            TaskPhase::Learn,
            TaskPhase::Plan,
            TaskPhase::Review,
            TaskPhase::TestLocally,
        ] {
            assert!(!write(phase).starts_with(BUILD_PROMPT_OPENING));
        }
    }

    #[test]
    fn lists_a_line_for_each_page_of_the_code_right_before_the_brain_in_plan_build_fix_and_review_briefs() {
        for phase in [TaskPhase::Plan, TaskPhase::Build, TaskPhase::Fix, TaskPhase::Review] {
            let prompt = write(phase);

            let pages = "## Pages of the code\n\nOpen only the pages your task needs.\n\n- `docs/code/list.md`: How the wish list is kept.\n- `docs/code/drawer.md`: The drawer component (warning: it has no summary line)\n\n## The project brain\n\n";
            assert!(prompt.contains(pages), "{phase:?}: {prompt}");
        }
    }

    #[test]
    fn tells_the_tester_and_the_learner_nothing_of_the_pages_of_the_code() {
        for phase in [
            TaskPhase::TestLocally,
            TaskPhase::TestAlpha,
            TaskPhase::TestMobile,
            TaskPhase::Learn,
        ] {
            let prompt = write(phase);

            assert!(!prompt.contains("Pages of the code"), "{phase:?}");
            assert!(!prompt.contains("docs/code/list.md"), "{phase:?}");
        }
    }

    #[test]
    fn leaves_the_section_out_when_the_project_has_no_pages_of_the_code() {
        for phase in [TaskPhase::Plan, TaskPhase::Build, TaskPhase::Fix, TaskPhase::Review] {
            let prompt = write_with_pages(phase, None);

            assert!(!prompt.contains("Pages of the code"), "{phase:?}");
            assert!(
                prompt.contains("## The project brain\n\n- R1: Never show an empty page."),
                "{phase:?}"
            );
        }
    }
}
