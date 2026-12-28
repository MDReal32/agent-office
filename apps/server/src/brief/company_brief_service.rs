use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::brief_answers::BriefAnswers;
use super::brief_edit::BriefEdit;
use super::brief_overview::BriefOverview;
use super::brief_study::BriefStudy;
use super::brief_study_service::BriefStudyService;
use super::brief_study_step::BriefStudyStep;
use super::company_brief::CompanyBrief;
use super::constants::COMPANY_BRIEF_FILE;
use super::exceptions::brief_changed_elsewhere::brief_changed_elsewhere;
use super::exceptions::brief_question_gone::brief_question_gone;
use super::exceptions::brief_study_under_way::brief_study_under_way;
use super::format_company_brief::format_company_brief;
use super::read_company_brief::read_company_brief;
use super::write_with_folder::write_with_folder;
use crate::events::office_event::OfficeEvent;
use crate::events::office_event_bus::OfficeEventBus;
use crate::exceptions::http_exception::HttpException;
use crate::exceptions::internal_server_error::internal_server_error;
use crate::validation::is_blank::is_blank;

/// Keeps the company brief in the workspace's file, where the founders' answers wait too, so neither is
/// lost with the office. Only one study runs at a time, and the page can't change the brief meanwhile.
#[derive(Debug)]
pub struct CompanyBriefService {
    pub workspace_root: Arc<PathBuf>,
    pub events: Arc<OfficeEventBus>,
    pub studies: BriefStudyService,
    pub study: Mutex<BriefStudy>,
}

impl CompanyBriefService {
    pub fn overview(&self) -> Result<BriefOverview, HttpException> {
        Ok(BriefOverview {
            brief: read_company_brief(&self.workspace_root)?,
            study: self.lock_study().clone(),
        })
    }

    pub fn edit(&self, edit: BriefEdit) -> Result<BriefOverview, HttpException> {
        {
            let _study = self.start_change()?;
            let current = read_company_brief(&self.workspace_root)?;
            if current.as_ref().map(|brief| &brief.text) != edit.replaces.as_ref() {
                return Err(brief_changed_elsewhere());
            }
            self.write(&CompanyBrief {
                text: edit.text,
                changes: None,
                ..current.unwrap_or_default()
            })?;
        }
        self.events.publish(OfficeEvent::BriefChanged);

        self.overview()
    }

    /// Keeps the answers and starts a study, which goes on when the page that asked goes away.
    pub fn start_study(self: &Arc<Self>, answers: BriefAnswers) -> Result<BriefOverview, HttpException> {
        let current = {
            let mut study = self.start_change()?;
            let current = self.save_answers(answers)?;
            *study = BriefStudy::Running {
                step: BriefStudyStep::Reading,
            };

            current
        };
        self.events.publish(OfficeEvent::BriefChanged);
        let service = self.clone();
        tokio::spawn(async move {
            let ended = match service.run_study(current).await {
                Ok(()) => BriefStudy::Idle,
                Err(reason) => {
                    tracing::warn!(reason, "the study for the company brief failed");
                    BriefStudy::Failed { reason }
                }
            };
            service.set_study(ended);
        });

        self.overview()
    }

    async fn run_study(&self, current: Option<CompanyBrief>) -> Result<(), String> {
        let brief = self
            .studies
            .study(current.as_ref(), |step| self.set_study(BriefStudy::Running { step }))
            .await?;
        let on_disk = read_company_brief(&self.workspace_root).map_err(|error| error.message)?;
        if on_disk != current {
            return Err(format!(
                "{COMPANY_BRIEF_FILE} was changed during the study, so it was left as it is"
            ));
        }

        self.write(&brief).map_err(|error| error.message)
    }

    fn save_answers(&self, answers: BriefAnswers) -> Result<Option<CompanyBrief>, HttpException> {
        let mut current = read_company_brief(&self.workspace_root)?;
        if answers.answers.is_empty() {
            return Ok(current);
        }
        for answer in answers.answers {
            let question = current
                .as_mut()
                .and_then(|brief| {
                    brief
                        .questions
                        .iter_mut()
                        .find(|asked| asked.question == answer.question)
                })
                .ok_or_else(brief_question_gone)?;
            question.answer = Some(answer.answer.trim().to_owned()).filter(|text| !is_blank(text));
        }
        if let Some(brief) = &current {
            self.write(brief)?;
        }

        Ok(current)
    }

    fn write(&self, brief: &CompanyBrief) -> Result<(), HttpException> {
        let markdown = format_company_brief(brief).map_err(internal_server_error)?;

        write_with_folder(&self.workspace_root.join(COMPANY_BRIEF_FILE), &markdown).map_err(internal_server_error)
    }

    fn start_change(&self) -> Result<MutexGuard<'_, BriefStudy>, HttpException> {
        let study = self.lock_study();
        if matches!(*study, BriefStudy::Running { .. }) {
            return Err(brief_study_under_way());
        }

        Ok(study)
    }

    fn set_study(&self, study: BriefStudy) {
        *self.lock_study() = study;
        self.events.publish(OfficeEvent::BriefChanged);
    }

    fn lock_study(&self) -> MutexGuard<'_, BriefStudy> {
        self.study.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
