use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::AtomicI64;

use super::build_program_servers::build_program_servers;
use super::build_step_access::build_step_access;
use super::build_step_environment::build_step_environment;
use super::choose_step_agent::choose_step_agent;
use super::find_evidence_folder::find_evidence_folder;
use super::find_others_folders::find_others_folders;
use super::list_roles::list_roles;
use super::step_error::StepError;
use super::work_tools::WorkTools;
use super::write_yarn_settings::write_yarn_settings;
use crate::brief::read_company_brief::read_company_brief;
use crate::claude::claude_session_options::ClaudeSessionOptions;
use crate::events::constants::OFFICE_WORK_PREFIX;
use crate::work::brain::describe_brain::describe_brain;
use crate::work::code_pages::list_code_pages::list_code_pages;
use crate::work::handoffs::describe_history::describe_history;
use crate::work::handoffs::handoff_writer::HandoffWriter;
use crate::work::handoffs::read_history::read_history;
use crate::work::ports::put_ports_in::put_ports_in;
use crate::work::prompts::build_role_instructions::build_role_instructions;
use crate::work::prompts::build_step_prompt::build_step_prompt;
use crate::work::prompts::step_brief::StepBrief;
use crate::work::reports::step_answer_schema::step_answer_schema;
use crate::work::repository::project_repository::ProjectRepository;
use crate::work::repository::repository_error::RepositoryError;
use crate::work::rules::list_unscoped_rules::list_unscoped_rules;
use crate::work::steps::build_sandbox_settings::build_sandbox_settings;
use crate::work::steps::constants::BUILT_IN_TOOLS;
use crate::work::steps::step_host::StepHost;
use crate::work::steps::step_run::StepRun;
use crate::work::talk::constants::THREAD_SERVER;
use crate::work::talk::describe_talk::describe_talk;
use crate::work::talk::speaker::Speaker;
use crate::work::talk::thread_part::ThreadPart;
use crate::work::talk::thread_server::ThreadServer;
use crate::work::tasks::feature::Feature;
use crate::work::tasks::task_phase::TaskPhase;
use crate::work::tasks::work_task::WorkTask;

/// The session of a step in its clone: who does it, what they may do and what they are told.
pub async fn prepare_step(
    tools: &Arc<WorkTools>,
    repository: &ProjectRepository,
    feature: &Feature,
    task: &WorkTask,
    clone: &Path,
    conflicts: &[String],
    first_port: u16,
) -> Result<StepRun, StepError> {
    let code_pages = if task.phase.reads_code_pages() {
        list_code_pages(repository, clone).await
    } else {
        None
    };
    let speaker = Speaker::of(task.phase);
    let agent = choose_step_agent(tools, &repository.name, speaker, task.agent.as_deref());
    let projects = tools.projects();
    let office = projects.offices.get(&repository.name);
    let roles = office
        .filter(|_| task.phase == TaskPhase::Plan)
        .map(|office| list_roles(office))
        .unwrap_or_default();
    let role_ids: Vec<String> = roles.iter().map(|role| role.id.clone()).collect();
    let evidence = make_folder(&find_evidence_folder(repository, task))?;
    let caches = make_folder(&repository.folder.join("caches"))?;
    let config = put_ports_in(&repository.config, first_port);
    let access = build_step_access(repository, &config, task.phase, clone.to_path_buf(), evidence);
    let environment = build_step_environment(&tools.agent_environment, &config.environment, &caches);
    write_yarn_settings(&repository.folder).map_err(|source| {
        StepError::Repository(RepositoryError::Files {
            action: "writing Yarn's settings".to_owned(),
            source,
        })
    })?;
    let mut hidden = projects.hidden.clone();
    hidden.extend(find_others_folders(
        repository,
        projects.repositories.values().map(AsRef::as_ref),
    ));
    hidden.push(repository.hub().join(".git").join("config"));
    let brain = repository.read_file(&repository.config.brain).unwrap_or_default();
    let brain = if task.phase == TaskPhase::Plan {
        brain
    } else {
        describe_brain(&brain, &repository.config.brain)
    };
    let company_brief = company_brief(tools, &repository.name, task.phase);
    let thread = describe_talk(&tools.talk, feature.id, speaker, ThreadPart::Newest)?;
    let question = tools.talk.open_question(task.id)?;
    let writer = HandoffWriter {
        task_id: task.id,
        role: speaker,
    };
    let history = describe_history(&read_history(&tools.handoffs, writer)?, &task.feedback);
    let unscoped_rules = if task.phase == TaskPhase::Learn {
        list_unscoped_rules(clone)
    } else {
        Vec::new()
    };
    let brief = StepBrief {
        task,
        feature,
        config: &config,
        first_port,
        project: &repository.name,
        roles: &roles,
        unscoped_rules: &unscoped_rules,
        code_pages: code_pages.as_deref(),
        brain: &brain,
        company_brief: company_brief.as_deref(),
        owner_language: &tools.company.language,
        conflicts,
        thread: thread.as_ref().map(|thread| thread.text.as_str()),
        question: question.as_ref(),
        history: history.as_deref(),
    };
    let prompt = build_step_prompt(&brief);
    if let Some(question) = &question {
        tools.talk.note_seen(question)?;
    }

    Ok(StepRun {
        options: ClaudeSessionOptions {
            cwd: clone.to_path_buf(),
            environment,
            model: Some(agent.model),
            backup_model: agent.backup_model,
            effort: Some(agent.effort),
            tools: Some(BUILT_IN_TOOLS.map(str::to_owned).to_vec()),
            append_system_prompt: build_role_instructions(
                task.phase,
                &repository.config,
                agent.instructions.as_deref(),
            ),
            settings: Some(build_sandbox_settings(&access, &hidden, &caches)),
            program_servers: build_program_servers(&repository.config, task.phase, &access.evidence),
            mcp_servers: vec![THREAD_SERVER.to_owned()],
            output_schema: Some(step_answer_schema(task.phase, &role_ids)),
            ..ClaudeSessionOptions::default()
        },
        host: Arc::new(StepHost::new(
            access,
            Some(ThreadServer {
                tools: tools.clone(),
                project: repository.name.clone(),
                feature_id: feature.id,
                task_id: task.id,
                speaker,
                brief: prompt.clone(),
                last_seen: AtomicI64::new(thread.as_ref().map_or(0, |thread| thread.last_id)),
            }),
        )),
        prompt,
        actor_id: agent.desk,
        work_id: format!("{OFFICE_WORK_PREFIX}{}-{}", task.id, tools.clock.now()),
        assignment: format!("{}: {}", repository.name, task.title),
    })
}

/// The brief of the project's own repository. A home's repository without one gets none, since another
/// product's customers and prices would lead the plan astray.
fn company_brief(tools: &WorkTools, project: &str, phase: TaskPhase) -> Option<String> {
    if phase != TaskPhase::Plan {
        return None;
    }

    let office = tools.office_of(project);
    let root = office
        .as_ref()
        .map_or(tools.workspace_root.as_path(), |office| office.root.as_path());
    read_company_brief(root)
        .unwrap_or_else(|error| {
            tracing::warn!(reason = error.message, "the company brief can't be read for a plan");
            None
        })
        .map(|brief| brief.text)
}

fn make_folder(folder: &Path) -> Result<std::path::PathBuf, StepError> {
    std::fs::create_dir_all(folder)
        .and_then(|()| folder.canonicalize())
        .map_err(|source| {
            StepError::Repository(RepositoryError::Files {
                action: format!("making {}", folder.display()),
                source,
            })
        })
}
