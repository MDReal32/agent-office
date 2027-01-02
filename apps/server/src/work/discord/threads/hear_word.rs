use super::constants::THREAD_BOOK;
use super::name_tags::name_tags;
use super::thread_book::ThreadBook;
use crate::work::discord::discord_message::DiscordMessage;
use crate::work::discord::pictures::saved_pictures::SavedPictures;
use crate::work::discord::server::constants::SERVER_PLACES;
use crate::work::discord::server::server_places::ServerPlaces;
use crate::work::flow::step_error::StepError;
use crate::work::owner::owner_place::OwnerPlace;
use crate::work::projects::note_messaged::note_messaged;
use crate::work::service::work_service::WorkService;
use crate::work::talk::question::Question;
use crate::work::talk::settle_question::settle_question;
use crate::work::talk::speaker::Speaker;
use crate::work::talk::talk_message::TalkMessage;

/// Does what the owner's word in a feature's thread asks for. It ends the discussion there, unless it
/// is a question itself. With nothing to end it goes to the colleague it is said to, and to nobody in
/// particular it goes to the coordinator, who can do something about it.
pub async fn hear_word(
    work: &WorkService,
    message: &DiscordMessage,
    pictures: &SavedPictures,
) -> Result<(), StepError> {
    let tools = &work.tools;
    let book: ThreadBook = tools.store.value(THREAD_BOOK)?.unwrap_or_default();
    let feature = match book.feature_of(&message.channel_id) {
        Some(id) => tools.store.feature(id)?,
        None => None,
    };
    let Some(feature) = feature else {
        return Ok(());
    };
    let said = tools.talk.store.messages(feature.id)?;
    if said
        .iter()
        .any(|earlier| earlier.discord_id.as_ref() == Some(&message.id))
    {
        return Ok(());
    }
    note_messaged(&tools.store, &feature.project)?;
    let places: ServerPlaces = tools.store.value(SERVER_PLACES)?.unwrap_or_default();
    let (text, tagged) = name_tags(message, &places);
    let text = text.trim();
    let replied = said
        .iter()
        .find(|earlier| earlier.discord_id.is_some() && earlier.discord_id.as_deref() == message.replies_to());
    let to = tagged.or(replied
        .map(|earlier| earlier.speaker)
        .filter(|&speaker| speaker != Speaker::Owner));
    let word = TalkMessage {
        to,
        discord_id: Some(message.id.clone()),
        ..TalkMessage::new(feature.id, Speaker::Owner, pictures.mention(text))
    };
    let is_unfinished = feature.state.is_unfinished();
    let question = find_question(work, feature.id, replied)?.filter(|_| is_unfinished);
    if let Some(question) = question {
        if !text.ends_with('?') {
            return settle_question(tools, &question, word).await;
        }
        let word = TalkMessage {
            question_id: Some(question.id),
            to: to.or(Some(question.asker)),
            ..word
        };

        return Ok(tools.talk.say(word, false).map(|_| ())?);
    }
    if is_unfinished && to.is_some_and(|to| to != Speaker::Coordinator) {
        return Ok(tools.talk.say(word, false).map(|_| ())?);
    }
    let to_coordinator = format!(
        "In the thread of #{} “{}”: {}",
        feature.id,
        feature.title,
        pictures.complete(text)
    );
    let place = OwnerPlace::Project(feature.project.clone());
    let source_id = format!("discord-{}", message.id);
    work.receive(&source_id, &place, &to_coordinator, &pictures.image_ids)?;

    Ok(tools.talk.say(TalkMessage { to: None, ..word }, false).map(|_| ())?)
}

/// The open question a word is about: the one it replies to, or else the newest one.
fn find_question(
    work: &WorkService,
    feature_id: i64,
    replied: Option<&TalkMessage>,
) -> rusqlite::Result<Option<Question>> {
    let mut open = work.tools.talk.store.questions()?;
    open.retain(|question| question.feature_id == feature_id && question.is_open());
    let named = replied.and_then(|earlier| earlier.question_id);
    let index = open.iter().position(|question| Some(question.id) == named);

    Ok(match index {
        Some(index) => Some(open.swap_remove(index)),
        None => open.pop(),
    })
}
