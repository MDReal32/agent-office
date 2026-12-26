use super::constants::QUESTION_TOPIC;
use super::keep_decision::keep_decision;
use super::question::Question;
use super::speaker::Speaker;
use super::talk_message::TalkMessage;
use crate::work::flow::step_error::StepError;
use crate::work::flow::work_tools::WorkTools;
use crate::work::tasks::decision::Decision;

/// Ends a question with the owner's word, which nobody discusses further.
pub async fn settle_question(tools: &WorkTools, question: &Question, word: TalkMessage) -> Result<(), StepError> {
    if let Some(feature) = tools.store.feature(question.feature_id)? {
        let decision = Decision {
            decision: word.text.trim().to_owned(),
            reason: format!("The owner's answer to: {}", question.text),
            rejected: String::new(),
        };
        keep_decision(tools, &feature.project, feature.id, &decision).await?;
    }
    tools.store.forget_note(&format!("{QUESTION_TOPIC}{}", question.id))?;
    tools.talk.close(
        question,
        TalkMessage {
            speaker: Speaker::Owner,
            ..word
        },
    )?;

    Ok(())
}
