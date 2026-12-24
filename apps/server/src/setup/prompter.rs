use std::future::Future;

use super::question::Question;
use super::setup_error::SetupError;
use super::tone::Tone;

/// How setup talks to the person: a terminal, or a script in the tests.
pub trait Prompter {
    fn say(&mut self, tone: Tone, text: &str) -> Result<(), SetupError>;

    /// Shows lines that belong together under a title.
    fn note(&mut self, title: &str, lines: &[String]) -> Result<(), SetupError>;

    /// Asks with `initial` filled in, until `check` accepts the answer. `check` answers the value to
    /// use, or what is wrong with it.
    fn ask(
        &mut self,
        question: Question<'_>,
        initial: &str,
        check: impl Fn(&str) -> Result<String, String>,
    ) -> Result<String, SetupError>;

    /// Asks for an answer that is never shown, until there is one. An empty answer keeps `saved`.
    fn ask_secret(&mut self, question: Question<'_>, saved: Option<&str>, missing: &str) -> Result<String, SetupError>;

    /// Answers the index of the choice picked, starting from `initial`.
    fn choose(&mut self, question: Question<'_>, choices: &[&str], initial: usize) -> Result<usize, SetupError>;

    /// Shows that `work` is going on until it ends.
    fn wait<T>(&mut self, what: &str, work: impl Future<Output = T>) -> impl Future<Output = Result<T, SetupError>>;
}
