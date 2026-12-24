use std::collections::VecDeque;
use std::future::Future;

use agent_office::setup::prompter::Prompter;
use agent_office::setup::question::Question;
use agent_office::setup::setup_error::SetupError;
use agent_office::setup::tone::Tone;

/// Answers setup's questions from a list, where an empty answer takes the default as Enter does, and
/// keeps every line said. Out of answers, it stops setup as Ctrl+C does.
pub struct ScriptedPrompter {
    answers: VecDeque<String>,
    pub said: Vec<String>,
}

impl ScriptedPrompter {
    pub fn new(answers: &[&str]) -> Self {
        Self {
            answers: answers.iter().map(|answer| (*answer).to_owned()).collect(),
            said: Vec::new(),
        }
    }

    pub fn has_said(&self, text: &str) -> bool {
        self.said.iter().any(|line| line.contains(text))
    }

    pub fn answers_left(&self) -> usize {
        self.answers.len()
    }

    fn next_answer(&mut self, question: Question<'_>) -> Result<String, SetupError> {
        self.said.push(format!("{}: {}", question.title, question.hint));

        self.answers.pop_front().ok_or(SetupError::Stopped)
    }
}

impl Prompter for ScriptedPrompter {
    fn say(&mut self, _tone: Tone, text: &str) -> Result<(), SetupError> {
        self.said.push(text.to_owned());
        Ok(())
    }

    fn note(&mut self, _title: &str, lines: &[String]) -> Result<(), SetupError> {
        self.said.extend_from_slice(lines);
        Ok(())
    }

    fn ask(
        &mut self,
        question: Question<'_>,
        initial: &str,
        check: impl Fn(&str) -> Result<String, String>,
    ) -> Result<String, SetupError> {
        loop {
            let answer = self.next_answer(question)?;
            match check(if answer.is_empty() { initial } else { &answer }) {
                Ok(answer) => return Ok(answer),
                Err(problem) => self.said.push(problem),
            }
        }
    }

    fn ask_secret(&mut self, question: Question<'_>, saved: Option<&str>, missing: &str) -> Result<String, SetupError> {
        loop {
            let answer = self.next_answer(question)?;
            match saved {
                _ if !answer.is_empty() => return Ok(answer),
                Some(saved) => return Ok(saved.to_owned()),
                None => self.said.push(missing.to_owned()),
            }
        }
    }

    fn choose(&mut self, question: Question<'_>, choices: &[&str], initial: usize) -> Result<usize, SetupError> {
        let answer = self.next_answer(question)?;
        if answer.is_empty() {
            return Ok(initial);
        }

        Ok(choices
            .iter()
            .position(|choice| choice.contains(answer.as_str()))
            .unwrap_or_else(|| panic!("no choice of {choices:?} holds {answer}")))
    }

    async fn wait<T>(&mut self, _what: &str, work: impl Future<Output = T>) -> Result<T, SetupError> {
        Ok(work.await)
    }
}
