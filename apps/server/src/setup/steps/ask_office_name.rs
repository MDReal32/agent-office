use crate::setup::prompter::Prompter;
use crate::setup::question::Question;
use crate::setup::setup_error::SetupError;

pub fn ask_office_name(prompter: &mut impl Prompter, saved: Option<&str>) -> Result<String, SetupError> {
    prompter.ask(
        Question {
            title: "Office name",
            hint: "What your office is called. Its repositories keep their own names.",
        },
        saved.unwrap_or_default(),
        |answer| match answer.trim() {
            "" => Err("The office needs a name.".to_owned()),
            name => Ok(name.to_owned()),
        },
    )
}
