use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::asked_study::AskedStudy;
use super::brief_answers::BriefAnswers;
use super::brief_edit::BriefEdit;
use super::brief_overview::BriefOverview;
use super::brief_place::BriefPlace;
use super::brief_places::BriefPlaces;
use super::brief_repository::BriefRepository;
use super::brief_study::BriefStudy;
use super::brief_study_service::BriefStudyService;
use super::brief_study_step::BriefStudyStep;
use super::company_brief::CompanyBrief;
use super::constants::{COMPANY_BRIEF_FILE, LIMIT_CHECK_INTERVAL, UNFINISHED_STUDIES};
use super::exceptions::brief_changed_elsewhere::brief_changed_elsewhere;
use super::exceptions::brief_question_gone::brief_question_gone;
use super::exceptions::brief_repository_not_found::brief_repository_not_found;
use super::exceptions::brief_study_under_way::brief_study_under_way;
use super::format_company_brief::format_company_brief;
use super::next_study::NextStudy;
use super::read_company_brief::read_company_brief;
use super::study_queue::StudyQueue;
use super::study_scope::StudyScope;
use super::write_with_folder::write_with_folder;
use crate::events::office_event::OfficeEvent;
use crate::events::office_event_bus::OfficeEventBus;
use crate::exceptions::http_exception::HttpException;
use crate::exceptions::internal_server_error::internal_server_error;
use crate::validation::is_blank::is_blank;
use crate::work::store::work_store_service::WorkStoreService;
use crate::work::usage::usage_watch_service::UsageWatchService;

/// Keeps each repository's company brief in the repository's file, where the founders' answers wait too,
/// so neither is lost with the office. Only one study runs at a time, and the page can't change a brief
/// meanwhile. The database keeps the studies that aren't finished, so a restart starts them again.
#[derive(Debug)]
pub struct CompanyBriefService {
    pub places: Arc<BriefPlaces>,
    pub events: Arc<OfficeEventBus>,
    pub studies: BriefStudyService,
    pub usage: Arc<UsageWatchService>,
    pub store: WorkStoreService,
    pub queue: Mutex<StudyQueue>,
}

impl CompanyBriefService {
    pub fn overview(&self, repository: Option<&str>) -> Result<BriefOverview, HttpException> {
        let place = self.find_place(repository)?;
        let brief = read_company_brief(&place.root)?;
        let queue = self.lock_queue();

        Ok(BriefOverview {
            repository: place.name.clone(),
            brief,
            study: queue.study_of(&place.name),
            repositories: self
                .places
                .current()
                .iter()
                .map(|place| BriefRepository {
                    name: place.name.clone(),
                    written: is_written(place),
                    study: queue.study_of(&place.name),
                })
                .collect(),
        })
    }

    pub fn edit(&self, repository: Option<&str>, edit: BriefEdit) -> Result<BriefOverview, HttpException> {
        let place = self.find_place(repository)?;
        {
            let _queue = self.start_change(&place)?;
            let current = read_company_brief(&place.root)?;
            if current.as_ref().map(|brief| &brief.text) != edit.replaces.as_ref() {
                return Err(brief_changed_elsewhere());
            }
            write(
                &place,
                &CompanyBrief {
                    text: edit.text,
                    changes: None,
                    ..current.unwrap_or_default()
                },
            )?;
        }
        self.events.publish(OfficeEvent::BriefChanged);

        self.overview(repository)
    }

    /// Keeps the answers and starts a study, which goes on when the page that asked goes away.
    pub fn start_study(
        self: &Arc<Self>,
        repository: Option<&str>,
        answers: BriefAnswers,
    ) -> Result<BriefOverview, HttpException> {
        let place = self.find_place(repository)?;
        {
            let mut queue = self.start_change(&place)?;
            save_answers(&place, answers)?;
            queue.add(AskedStudy {
                repository: place.name.clone(),
                waits_for_limit: false,
            });
            self.keep_unfinished(&queue)?;
        }
        self.work_on_queue();

        self.overview(repository)
    }

    /// Has every repository in `scope` studied that isn't already, one after another and each only while
    /// the plan's usage lets new work start.
    pub fn start_studies(
        self: &Arc<Self>,
        repository: Option<&str>,
        scope: StudyScope,
    ) -> Result<BriefOverview, HttpException> {
        self.find_place(repository)?;
        {
            let mut queue = self.lock_queue();
            for place in self.places.current().iter() {
                let is_in_scope = scope == StudyScope::All || !is_written(place);
                if is_in_scope && !queue.is_running(&place.name) && !queue.is_waiting(&place.name) {
                    queue.add(AskedStudy {
                        repository: place.name.clone(),
                        waits_for_limit: true,
                    });
                }
            }
            self.keep_unfinished(&queue)?;
        }
        self.work_on_queue();

        self.overview(repository)
    }

    /// Starts what the last run of the office left unfinished, the study it was in the middle of included.
    pub fn resume_studies(self: &Arc<Self>) -> rusqlite::Result<()> {
        let unfinished: Vec<AskedStudy> = self.store.value(UNFINISHED_STUDIES)?.unwrap_or_default();
        let places = self.places.current();
        let known: Vec<_> = unfinished
            .into_iter()
            .filter(|study| places.iter().any(|place| place.name == study.repository))
            .collect();
        if known.is_empty() {
            return Ok(());
        }

        {
            let mut queue = self.lock_queue();
            for study in known {
                queue.add(study);
            }
        }
        self.work_on_queue();

        Ok(())
    }

    fn work_on_queue(self: &Arc<Self>) {
        self.events.publish(OfficeEvent::BriefChanged);
        if !self.lock_queue().start_work() {
            return;
        }

        let service = self.clone();
        tokio::spawn(async move {
            loop {
                let may_start = service.usage.allowance().may_take_new_jobs();
                let next = service.lock_queue().take_next(may_start);
                match next {
                    NextStudy::Repository(repository) => service.study(&repository).await,
                    NextStudy::AfterTheLimit => service.wait_for_limit().await,
                    NextStudy::Nothing => break,
                }
            }
        });
    }

    /// Has the usage read, which nobody else does while the office has no work, and waits a moment when it
    /// still lets nothing start.
    async fn wait_for_limit(&self) {
        self.usage.refresh().await;
        if !self.usage.allowance().may_take_new_jobs() {
            tokio::time::sleep(LIMIT_CHECK_INTERVAL).await;
        }
    }

    async fn study(&self, repository: &str) {
        self.set_study(
            repository,
            BriefStudy::Running {
                step: BriefStudyStep::Reading,
            },
        );
        let ended = match self.run_study(repository).await {
            Ok(()) => BriefStudy::Idle,
            Err(reason) => {
                tracing::warn!(repository, reason, "the study for the company brief failed");
                BriefStudy::Failed { reason }
            }
        };
        {
            let mut queue = self.lock_queue();
            queue.finish(repository, ended);
            if let Err(error) = self.keep_unfinished(&queue) {
                tracing::error!(
                    repository,
                    reason = error.message,
                    "a finished study stays noted as unfinished"
                );
            }
        }
        self.events.publish(OfficeEvent::BriefChanged);
    }

    async fn run_study(&self, repository: &str) -> Result<(), String> {
        let place = self.find_place(Some(repository)).map_err(|error| error.message)?;
        let current = read_company_brief(&place.root).map_err(|error| error.message)?;
        let brief = self
            .studies
            .study(&place, current.as_ref(), |step| {
                self.set_study(repository, BriefStudy::Running { step });
            })
            .await?;
        let on_disk = read_company_brief(&place.root).map_err(|error| error.message)?;
        if on_disk != current {
            return Err(format!(
                "{COMPANY_BRIEF_FILE} was changed during the study, so it was left as it is"
            ));
        }

        write(&place, &brief).map_err(|error| error.message)
    }

    fn find_place(&self, repository: Option<&str>) -> Result<BriefPlace, HttpException> {
        self.places
            .current()
            .iter()
            .find(|place| repository.is_none_or(|name| name == place.name))
            .cloned()
            .ok_or_else(|| brief_repository_not_found(repository.unwrap_or_default()))
    }

    fn start_change(&self, place: &BriefPlace) -> Result<MutexGuard<'_, StudyQueue>, HttpException> {
        let queue = self.lock_queue();
        if queue.is_running(&place.name) {
            return Err(brief_study_under_way());
        }

        Ok(queue)
    }

    fn keep_unfinished(&self, queue: &StudyQueue) -> Result<(), HttpException> {
        self.store
            .set_value(UNFINISHED_STUDIES, &queue.unfinished())
            .map_err(internal_server_error)
    }

    fn set_study(&self, repository: &str, study: BriefStudy) {
        self.lock_queue().set(repository, study);
        self.events.publish(OfficeEvent::BriefChanged);
    }

    fn lock_queue(&self) -> MutexGuard<'_, StudyQueue> {
        self.queue.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn is_written(place: &BriefPlace) -> bool {
    place.root.join(COMPANY_BRIEF_FILE).is_file()
}

fn save_answers(place: &BriefPlace, answers: BriefAnswers) -> Result<(), HttpException> {
    if answers.answers.is_empty() {
        return Ok(());
    }
    let mut current = read_company_brief(&place.root)?.ok_or_else(brief_question_gone)?;
    for answer in answers.answers {
        let question = current
            .questions
            .iter_mut()
            .find(|asked| asked.question == answer.question)
            .ok_or_else(brief_question_gone)?;
        question.answer = Some(answer.answer.trim().to_owned()).filter(|text| !is_blank(text));
    }

    write(place, &current)
}

fn write(place: &BriefPlace, brief: &CompanyBrief) -> Result<(), HttpException> {
    let markdown = format_company_brief(brief).map_err(internal_server_error)?;

    write_with_folder(&place.root.join(COMPANY_BRIEF_FILE), &markdown).map_err(internal_server_error)
}
