use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use tokio::sync::{Notify, watch};

use super::choose_steps::choose_steps;
use super::constants::{LIMITS_TOPIC, PAUSED, TICK, TOLD_OF_LIMITS};
use super::describe_time::describe_time;
use super::describe_usage::describe_usage;
use super::find_standstill::find_standstill;
use super::running_step::RunningStep;
use crate::work::chat::constants::OFFICE_SOURCE;
use crate::work::flow::interrupt_step::interrupt_step;
use crate::work::flow::interruption::Interruption;
use crate::work::flow::name_step_folder::name_step_folder;
use crate::work::flow::run_step::run_step;
use crate::work::flow::settle_error::settle_error;
use crate::work::flow::step_error::StepError;
use crate::work::flow::work_tools::WorkTools;
use crate::work::handoffs::handoff_ending::HandoffEnding;
use crate::work::ideas::idea_round_service::IdeaRoundService;
use crate::work::messages::find_mentioned_project::find_mentioned_project;
use crate::work::owner::feature_topic::feature_topic;
use crate::work::owner::owner_note::OwnerNote;
use crate::work::owner::owner_place::OwnerPlace;
use crate::work::preparation::preparation_service::PreparationService;
use crate::work::projects::constants::PROJECT_QUEUES;
use crate::work::projects::note_messaged::note_messaged;
use crate::work::projects::project_queues::ProjectQueues;
use crate::work::queue::order_tasks::order_tasks;
use crate::work::release::release_service::ReleaseService;
use crate::work::steps::step_order::StepOrder;
use crate::work::steps::stop_leftover_programs::stop_leftover_programs;
use crate::work::talk::choose_turn::choose_turn;
use crate::work::talk::is_silence_counted::is_silence_counted;
use crate::work::talk::release_waiting_tasks::release_waiting_tasks;
use crate::work::talk::talk_round_service::TalkRoundService;
use crate::work::tasks::feature::Feature;
use crate::work::tasks::feature_state::FeatureState;
use crate::work::tasks::task_kind::TaskKind;
use crate::work::tasks::task_phase::TaskPhase;
use crate::work::tasks::task_state::TaskState;
use crate::work::tasks::work_task::WorkTask;
use crate::work::usage::allowance::Allowance;
use crate::workspace::worktree_mode::WorktreeMode;

/// The office working by itself. All it knows is in the store, so it goes on after a restart where it
/// was.
#[derive(Debug)]
pub struct WorkService {
    pub tools: Arc<WorkTools>,
    pub running: Mutex<HashMap<i64, RunningStep>>,
    pub wake: Arc<Notify>,
    pub releases: ReleaseService,
    pub rounds: TalkRoundService,
    pub ideas: IdeaRoundService,
    pub preparations: PreparationService,
    /// The projects that came while agents were at work, each with the tasks that were under way then.
    newcomers: Mutex<HashMap<String, Vec<i64>>>,
    /// The projects of a repository that is about to leave the office.
    held: Mutex<HashSet<String>>,
    /// Tells whoever answers the owner that a message came.
    pub inbox: watch::Sender<()>,
}

impl WorkService {
    pub fn new(tools: Arc<WorkTools>) -> Self {
        Self {
            releases: ReleaseService::new(tools.clone()),
            rounds: TalkRoundService::default(),
            ideas: IdeaRoundService::default(),
            preparations: PreparationService::default(),
            wake: tools.talk.moved.clone(),
            tools,
            running: Mutex::default(),
            newcomers: Mutex::default(),
            held: Mutex::default(),
            inbox: watch::Sender::new(()),
        }
    }

    /// Runs for as long as the office does.
    pub async fn run(self: Arc<Self>) {
        self.recover().await;
        loop {
            if let Err(error) = self.tick().await {
                tracing::error!(%error, "the office's work can't be read or kept");
            }
            tokio::select! {
                () = self.wake.notified() => {}
                () = tokio::time::sleep(TICK) => {}
            }
        }
    }

    /// Takes over the steps an office that was killed left behind: their agents are gone, but what
    /// they started may still run, and what they wrote isn't committed.
    pub async fn recover(&self) {
        if let Err(error) = self.preparations.retry_failed(&self.tools) {
            tracing::error!(%error, "the projects' preparations can't be read");
        }
        let tasks = self.tools.store.tasks().unwrap_or_else(|error| {
            tracing::error!(%error, "the office's work can't be read");
            Vec::new()
        });
        for task in tasks.iter().filter(|task| task.state == TaskState::Running) {
            if let Some(clone) = &task.clone {
                stop_leftover_programs(clone).await;
            }
            let outcome = match self.tools.repository_of(&task.project) {
                Some(repository) => {
                    let interruption = Interruption {
                        clone: repository.find_step_folder(&name_step_folder(task.id, task.phase)),
                        ending: HandoffEnding::Saved,
                        note: None,
                        has_begun: task.session_id.is_some(),
                        waits_for_question: None,
                    };
                    interrupt_step(&self.tools, &repository, task, interruption).await
                }
                None => Err(StepError::Unavailable("its project is gone".to_owned())),
            };
            if let Err(error) = outcome {
                self.fail(task.id, error);
            }
        }
    }

    /// Looks at everything once: what the usage allows, what is stuck, and what can start.
    pub async fn tick(&self) -> rusqlite::Result<()> {
        self.forget_finished();
        release_waiting_tasks(&self.tools)?;
        self.activate_features()?;
        let has_running = !self.lock().is_empty();
        self.save_paused_projects()?;
        let mut startable = self.startable()?;
        let is_paused = self.is_paused()?;
        let has_turn = choose_turn(&self.tools)?.is_some() || self.ideas.has_open_comment(&self.tools)?;
        let unprepared = self.find_unprepared()?;
        let needs_reading = has_turn || unprepared.is_some() || !startable.is_empty() || self.waits_blindly()?;
        let has_only_new = !has_running && !startable.is_empty() && !startable.iter().any(WorkTask::is_begun);
        let may_rest = has_only_new && !has_turn && self.tools.usage.allowance() == Allowance::NoNewJobs;
        if has_running || (needs_reading && !is_paused && !may_rest) {
            self.tools.usage.refresh().await;
        }
        let allowance = self.tools.usage.allowance();
        if is_paused || allowance == Allowance::Pause {
            self.order_all(StepOrder::Save);
            self.rounds.stop();
            self.ideas.stop();
            self.preparations.stop();
        }
        if !is_paused {
            let waits = match allowance {
                Allowance::Pause | Allowance::NoNewTasks => has_running || !startable.is_empty(),
                Allowance::NoNewJobs => has_only_new,
                Allowance::Normal | Allowance::FewAgents | Allowance::Unknown => false,
            };
            self.tell_of_limits(allowance, waits)?;
        }
        let may_start = !is_paused && allowance.may_start();
        let may_take_new = !is_paused && allowance.may_take_new_jobs();
        let has_place = allowance == Allowance::Normal || self.lock().len() < self.count_places(allowance);
        self.rounds.look(&self.tools, may_start && has_place)?;
        self.ideas.look(&self.tools, may_start && has_place)?;
        if let Some(project) = unprepared.filter(|_| may_take_new && has_place) {
            self.prepare(project);
        }
        if may_start {
            startable.retain(|task| may_take_new || task.is_begun());
            self.start_steps(startable, allowance)?;
        }

        self.park_standstills()?;

        self.releases.look()
    }

    /// Whether silence can't be counted since the usage isn't known. An idle office lets its reading run
    /// out before it asks for another.
    fn waits_blindly(&self) -> rusqlite::Result<bool> {
        Ok(self.tools.usage.allowance() == Allowance::Unknown && is_silence_counted(&self.tools)?)
    }

    pub fn is_paused(&self) -> rusqlite::Result<bool> {
        Ok(self.tools.store.value(PAUSED)?.unwrap_or(false))
    }

    pub fn project_queues(&self) -> rusqlite::Result<ProjectQueues> {
        Ok(self.tools.store.value(PROJECT_QUEUES)?.unwrap_or_default())
    }

    pub fn running_count(&self) -> usize {
        self.lock().values().filter(|step| !step.handle.is_finished()).count()
    }

    /// Takes a message of the owner's, once, by the name it has where it was written, and shows it in
    /// the office's chat.
    pub fn receive(
        &self,
        source_id: &str,
        place: &OwnerPlace,
        text: &str,
        image_ids: &[String],
    ) -> rusqlite::Result<()> {
        let tools = &self.tools;
        if tools.store.add_incoming(source_id, place, text, image_ids)? {
            tools.presence.note_message(tools.clock.now());
            if !source_id.starts_with(OFFICE_SOURCE) {
                tools.presence.note_sign(tools.clock.now());
            }
            if let Some(project) = find_mentioned_project(text, &tools.projects().configs).or(place.project()) {
                note_messaged(&tools.store, project)?;
            }
            tools.chat.say_as_owner(text, image_ids);
            self.inbox.send_replace(());
        }

        Ok(())
    }

    /// Has whoever works on a project the owner holds, or on one that is leaving, save and stop.
    fn save_paused_projects(&self) -> rusqlite::Result<()> {
        let queues = self.project_queues()?;
        let held = self.held();
        for step in self
            .lock()
            .values()
            .filter(|step| queues.is_paused(&step.project) || held.contains(&step.project))
        {
            give_order(step, StepOrder::Save);
        }

        Ok(())
    }

    /// Keeps anything new from starting in the projects of a repository that is leaving, and has whoever
    /// works there save and stop.
    pub fn hold(&self, projects: &[String]) {
        self.held().extend(projects.iter().cloned());
        if self
            .preparations
            .current()
            .is_some_and(|project| projects.contains(&project))
        {
            self.preparations.stop();
        }
        for step in self.lock().values().filter(|step| projects.contains(&step.project)) {
            give_order(step, StepOrder::Save);
        }
    }

    /// Lets the work in held projects go on.
    pub fn let_go(&self, projects: &[String]) {
        self.held().retain(|project| !projects.contains(project));
        self.wake.notify_one();
    }

    /// How many steps are under way in these projects.
    pub fn count_running_in(&self, projects: &[String]) -> usize {
        self.lock()
            .values()
            .filter(|step| projects.contains(&step.project) && !step.handle.is_finished())
            .count()
    }

    /// Has the steps of a feature the owner paused save and stop.
    pub fn save_feature(&self, feature_id: i64) -> rusqlite::Result<()> {
        for task in self.tools.store.tasks()? {
            if task.feature_id == feature_id {
                self.order_one(task.id, StepOrder::Save);
            }
        }

        Ok(())
    }

    /// Stops the step of a task the owner cancelled.
    pub fn stop_task(&self, task_id: i64) {
        if let Some(step) = self.lock().get(&task_id) {
            step.orders.send_replace(StepOrder::Cancel);
        }
    }

    /// Tells every running step to save, once.
    fn order_all(&self, order: StepOrder) {
        for step in self.lock().values() {
            give_order(step, order);
        }
    }

    fn order_one(&self, task_id: i64, order: StepOrder) {
        if let Some(step) = self.lock().get(&task_id) {
            give_order(step, order);
        }
    }

    /// A step that ended without settling its task, as one that panicked does, counts as the office's
    /// own failure.
    fn forget_finished(&self) {
        let finished: Vec<i64> = self
            .lock()
            .iter()
            .filter(|(_, step)| step.handle.is_finished())
            .map(|(id, _)| *id)
            .collect();
        for id in finished {
            self.lock().remove(&id);
            self.fail(
                id,
                StepError::Unavailable("the office stopped in the middle of its step".to_owned()),
            );
        }
    }

    fn fail(&self, task_id: i64, error: StepError) {
        let now = self.tools.clock.now();
        if let Err(error) = self
            .tools
            .change_running(task_id, |task| settle_error(task, error, now))
        {
            tracing::error!(task_id, %error, "a step's end can't be kept");
        }
    }

    /// Takes up the next feature of each project that works on none, and gives a feature that has no
    /// task yet the one that plans it.
    fn activate_features(&self) -> rusqlite::Result<()> {
        let features = self.tools.store.features()?;
        let queues = self.project_queues()?;
        for project in self
            .tools
            .projects()
            .repositories
            .keys()
            .filter(|project| !queues.is_paused(project) && !self.is_held(project))
        {
            let own = |state| {
                features
                    .iter()
                    .filter(move |feature| feature.project == *project && feature.state == state)
            };
            if own(FeatureState::Active).next().is_some() {
                continue;
            }
            let next =
                own(FeatureState::Queued).min_by_key(|feature| (std::cmp::Reverse(feature.priority), feature.id));
            if let Some(feature) = next {
                self.tools.store.change_feature(feature.id, |feature| {
                    if feature.state == FeatureState::Queued {
                        feature.state = FeatureState::Active;
                    }
                })?;
            }
        }
        let tasks = self.tools.store.tasks()?;
        for feature in self.active_features()? {
            if !tasks.iter().any(|task| task.feature_id == feature.id) {
                self.tools.store.add_task(WorkTask {
                    priority: feature.priority,
                    ..WorkTask::new(
                        feature.id,
                        &feature.project,
                        TaskKind::Plan,
                        format!("Plan: {}", feature.request),
                    )
                })?;
            }
        }

        Ok(())
    }

    /// Keeps agents out of new projects until those at work now are done: what an agent may not read is
    /// settled as it starts, and theirs doesn't name these.
    pub fn expect_newcomers(&self, projects: Vec<String>) {
        let running: Vec<i64> = self.lock().keys().copied().collect();
        self.newcomers
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .extend(projects.into_iter().map(|project| (project, running.clone())));
    }

    /// Whether a new project still waits for the agents that were at work when it came.
    fn is_awaited(&self, project: &str) -> bool {
        let mut newcomers = self.newcomers.lock().unwrap_or_else(PoisonError::into_inner);
        let running = self.lock();
        let is_awaited = newcomers
            .get(project)
            .is_some_and(|earlier| earlier.iter().any(|task_id| running.contains_key(task_id)));
        if !is_awaited {
            newcomers.remove(project);
        }

        is_awaited
    }

    fn is_held(&self, project: &str) -> bool {
        self.held().contains(project)
    }

    /// Whether something new may start in a project: the owner doesn't hold it, it isn't leaving, and
    /// the agents that were at work when it came are done.
    fn may_start_in(&self, queues: &ProjectQueues, project: &str) -> bool {
        !queues.is_paused(project) && !self.is_held(project) && !self.is_awaited(project)
    }

    fn active_features(&self) -> rusqlite::Result<Vec<Feature>> {
        let mut features = self.tools.store.features()?;
        features.retain(|feature| feature.state == FeatureState::Active);

        Ok(features)
    }

    /// The tasks a step can start for now. Those of a project the office no longer has rest: nobody
    /// works on them, and they are kept.
    fn startable(&self) -> rusqlite::Result<Vec<WorkTask>> {
        let queues = self.project_queues()?;
        let known = self.tools.projects();
        let mut startable = order_tasks(
            &self.tools.store.tasks()?,
            &self.tools.store.features()?,
            self.tools.clock.now(),
        );
        startable
            .retain(|task| known.repositories.contains_key(&task.project) && self.may_start_in(&queues, &task.project));
        let mut ready = Vec::new();
        for task in startable {
            if !self.waits_for_preparation(&task)? {
                ready.push(task);
            }
        }

        Ok(ready)
    }

    fn find_unprepared(&self) -> rusqlite::Result<Option<String>> {
        let queues = self.project_queues()?;

        self.preparations
            .find_next(&self.tools, |project| self.may_start_in(&queues, project))
    }

    /// Starts a project's preparation, unless the project began to leave meanwhile.
    fn prepare(&self, project: String) {
        let held = self.held();
        if !held.contains(&project) {
            self.preparations.start(&self.tools, project);
        }
    }

    /// Whether a task would only learn what the project's preparation is about to.
    fn waits_for_preparation(&self, task: &WorkTask) -> rusqlite::Result<bool> {
        Ok(task.phase == TaskPhase::Learn
            && task.session_id.is_none()
            && self.preparations.preparation_of(&self.tools, &task.project)?.is_open())
    }

    fn start_steps(&self, startable: Vec<WorkTask>, allowance: Allowance) -> rusqlite::Result<()> {
        let running_projects: Vec<String> = self.lock().values().map(|step| step.project.clone()).collect();
        let is_speaking =
            self.rounds.is_speaking() || self.ideas.is_speaking() || self.preparations.current().is_some();
        let speaking = usize::from(allowance != Allowance::Normal && is_speaking);
        let places = self
            .count_places(allowance)
            .saturating_sub(running_projects.len() + speaking);
        if startable.is_empty() || places == 0 {
            return Ok(());
        }
        let one_by_one: Vec<String> = self
            .tools
            .projects()
            .repositories
            .values()
            .filter(|repository| repository.worktrees == WorktreeMode::Off)
            .map(|repository| repository.name.clone())
            .collect();
        let mut chosen = Vec::new();
        let held = self.held();
        self.tools
            .store
            .change_value(PROJECT_QUEUES, |queues: &mut ProjectQueues| {
                let startable = startable
                    .into_iter()
                    .filter(|task| !queues.is_paused(&task.project) && !held.contains(&task.project))
                    .collect();
                chosen = choose_steps(startable, &running_projects, &one_by_one, queues, places);
            })?;
        for task in chosen {
            self.tools.store.change_task(task.id, |task| {
                task.state = TaskState::Running;
                task.waits_until = None;
            })?;
            self.start_step(&task);
        }
        drop(held);

        Ok(())
    }

    /// How many agents may work at once.
    fn count_places(&self, allowance: Allowance) -> usize {
        let config = &self.tools.config;

        match allowance {
            Allowance::Normal => config.parallel_agents,
            Allowance::FewAgents | Allowance::NoNewJobs => config.few_agents.min(config.parallel_agents),
            Allowance::NoNewTasks | Allowance::Pause | Allowance::Unknown => 0,
        }
    }

    fn start_step(&self, task: &WorkTask) {
        let (orders, listener) = watch::channel(StepOrder::GoOn);
        let (tools, wake, id) = (self.tools.clone(), self.wake.clone(), task.id);
        let handle = tokio::spawn(async move {
            run_step(&tools, id, listener).await;
            wake.notify_one();
        });
        self.lock().insert(
            id,
            RunningStep {
                project: task.project.clone(),
                orders,
                handle,
            },
        );
    }

    /// Says once that the work waits for the plan, and until when.
    fn tell_of_limits(&self, allowance: Allowance, waits: bool) -> rusqlite::Result<()> {
        let store = &self.tools.store;
        let was_told = store.value(TOLD_OF_LIMITS)?.unwrap_or(false);
        if allowance.may_take_new_jobs() && was_told {
            store.forget_note(LIMITS_TOPIC)?;
            return store.set_value(TOLD_OF_LIMITS, &false);
        }
        if !waits || was_told {
            return Ok(());
        }
        let until = self.tools.usage.new_jobs_time().map_or_else(
            || "when it's free again".to_owned(),
            |time| describe_time(time, &self.tools.company_time()),
        );
        let what = match allowance {
            Allowance::Pause => "We hit our Claude limit, so the office saved everything and waits",
            Allowance::NoNewJobs => "We're close to our Claude limit, so the office takes no new jobs",
            _ => "Our Claude limit is almost used up, so the office starts nothing new",
        };
        self.tools.tell_owner(OwnerNote::news(
            LIMITS_TOPIC,
            format!(
                "{what} ({}). It goes on by itself {until}.",
                describe_usage(&self.tools.usage.usage())
            ),
        ));

        store.set_value(TOLD_OF_LIMITS, &true)
    }

    /// Parks a feature none of whose tasks can go on, so the project's next one can.
    fn park_standstills(&self) -> rusqlite::Result<()> {
        let tasks = self.tools.store.tasks()?;
        for feature in self.active_features()? {
            let own: Vec<WorkTask> = tasks
                .iter()
                .filter(|task| task.feature_id == feature.id)
                .cloned()
                .collect();
            let Some(reason) = find_standstill(&own).filter(|_| !own.is_empty()) else {
                continue;
            };
            let parked = self.tools.store.change_feature(feature.id, |feature| {
                if feature.state == FeatureState::Active {
                    feature.state = FeatureState::Parked;
                    feature.reason = Some(reason.clone());
                }
            })?;
            if parked.is_some_and(|feature| feature.state == FeatureState::Parked) {
                self.wake.notify_one();
                if is_owner_asked(&own) {
                    continue;
                }
                self.tools.tell_owner(
                    OwnerNote::question(
                        &feature_topic(feature.id),
                        format!(
                            "“{}” is stuck and I need you. {reason}. When it's sorted, say “resume #{}”.",
                            feature.title, feature.id
                        ),
                    )
                    .about(&feature.project),
                );
            }
        }

        Ok(())
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<i64, RunningStep>> {
        self.running.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The projects that are leaving. A step starts under this lock, so whoever holds a project finds
    /// every step that began before.
    fn held(&self) -> MutexGuard<'_, HashSet<String>> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Whether all that holds these tasks up are questions the owner was asked already.
fn is_owner_asked(tasks: &[WorkTask]) -> bool {
    let mut parked = tasks.iter().filter(|task| task.state == TaskState::Parked).peekable();

    parked.peek().is_some() && parked.all(|task| task.waits_for_question.is_some())
}

fn give_order(step: &RunningStep, order: StepOrder) {
    step.orders.send_if_modified(|current| {
        let is_new = *current == StepOrder::GoOn;
        if is_new {
            *current = order;
        }
        is_new
    });
}
