use std::future::Future;
use std::io::{IsTerminal, stdin, stdout};
use std::pin::pin;

use ratatui::crossterm::event::{Event, KeyCode};
use ratatui::crossterm::terminal::size;
use ratatui::text::{Line, Span};

use super::apply_key::apply_key;
use super::constants::{
    DONE_MARK, FRAME_END, FRAME_SIDE, FRAME_START, GUTTER_WIDTH, INFO_MARK, PICKED_MARK, PROBLEM_ROWS,
    SAVED_SECRET_HINT, SECRET_MASK, SPINNER, SPINNER_STEP, STOPPED_MARK, SUCCESS_MARK, UNPICKED_MARK, WARNING_MARK,
};
use super::field_view::FieldView;
use super::inline_screen::InlineScreen;
use super::key_outcome::KeyOutcome;
use super::note_lines::note_lines;
use super::paint::{ACTIVE, DIMMED, DONE, FRAME, INFO, STOPPED, TITLE, WARNING};
use super::print_line::print_line;
use super::question_lines::question_lines;
use super::text_field::TextField;
use super::wrap_text::wrap_text;
use crate::setup::prompter::Prompter;
use crate::setup::question::Question;
use crate::setup::setup_error::SetupError;
use crate::setup::tone::Tone;

const DEFAULT_WIDTH: u16 = 80;

/// How a saved or typed secret is shown once answered, whatever its length.
const ANSWERED_SECRET_LENGTH: usize = 8;

/// Asks setup's questions in the terminal, inside one frame that runs down the left side.
#[derive(Default)]
pub struct TerminalPrompter {
    /// Lines said right after each other stand together, without a gap.
    is_after_line: bool,
    /// A question that was stopped leaves the gap above it behind.
    is_after_gap: bool,
}

impl TerminalPrompter {
    pub fn open(title: &str) -> Result<Self, SetupError> {
        if !stdin().is_terminal() || !stdout().is_terminal() {
            return Err(SetupError::NoTerminal);
        }
        let mut prompter = Self::default();
        prompter.print(vec![Line::from(vec![
            Span::styled(format!("{FRAME_START}  "), FRAME),
            Span::styled(title.to_owned(), TITLE),
        ])])?;

        Ok(prompter)
    }

    /// Ends the frame, with how to start the office.
    pub fn finish(mut self, text: &str) -> Result<(), SetupError> {
        self.leave_gap()?;
        self.print(marked_lines(FRAME_END, FRAME, " ", text))
    }

    /// Ends the frame with why setup stopped.
    pub fn stop(mut self, text: &str) -> Result<(), SetupError> {
        self.leave_gap()?;
        self.print(marked_lines(STOPPED_MARK, STOPPED, " ", text))
    }

    fn print(&mut self, lines: Vec<Line<'_>>) -> Result<(), SetupError> {
        self.is_after_gap = false;
        lines
            .iter()
            .try_for_each(|line| print_line(&mut stdout(), line))
            .map_err(SetupError::Terminal)
    }

    fn leave_gap(&mut self) -> Result<(), SetupError> {
        self.is_after_line = false;
        if self.is_after_gap {
            return Ok(());
        }
        self.print(vec![Line::styled(FRAME_SIDE, FRAME)])?;
        self.is_after_gap = true;

        Ok(())
    }

    /// Leaves the question with its answer where it was asked.
    fn print_answered(&mut self, title: &str, answer: &str) -> Result<(), SetupError> {
        self.print(vec![
            Line::from(vec![
                Span::styled(format!("{DONE_MARK}  "), DONE),
                Span::styled(title.to_owned(), TITLE),
            ]),
            Line::from(vec![
                Span::styled(format!("{FRAME_SIDE}  "), FRAME),
                Span::styled(answer.to_owned(), DIMMED),
            ]),
        ])
    }

    /// Keeps the field open until `check` accepts what is in it.
    fn read_field<T>(
        &mut self,
        question: Question<'_>,
        initial: &str,
        placeholder: Option<&str>,
        is_secret: bool,
        check: impl Fn(&str) -> Result<T, String>,
    ) -> Result<T, SetupError> {
        self.leave_gap()?;
        let rows = question_lines(question, terminal_width()).len() as u16 + PROBLEM_ROWS + 2;
        let mut screen = InlineScreen::open(rows).map_err(SetupError::Terminal)?;
        let mut field = TextField::new(initial);
        let mut problem: Option<String> = None;
        loop {
            let view = FieldView {
                question,
                field: &field,
                is_secret,
                placeholder: placeholder.unwrap_or_default(),
                problem: problem.as_deref(),
            };
            screen
                .draw(|width| {
                    let (lines, cursor) = view.lines(width);
                    (lines, Some(cursor))
                })
                .map_err(SetupError::Terminal)?;

            let outcome = match screen.read_event().map_err(SetupError::Terminal)? {
                Event::Key(key) => apply_key(&mut field, key),
                Event::Paste(text) => {
                    field.insert(&text);
                    KeyOutcome::Edited
                }
                _ => continue,
            };
            match outcome {
                KeyOutcome::Edited => problem = None,
                KeyOutcome::Stopped => return Err(SetupError::Stopped),
                KeyOutcome::Answered => match check(field.text().trim()) {
                    Ok(answer) => return Ok(answer),
                    Err(message) => problem = Some(message),
                },
            }
        }
    }
}

impl Prompter for TerminalPrompter {
    fn say(&mut self, tone: Tone, text: &str) -> Result<(), SetupError> {
        if !self.is_after_line {
            self.leave_gap()?;
        }
        self.is_after_line = true;
        let (mark, style) = match tone {
            Tone::Info => (INFO_MARK, INFO),
            Tone::Success => (SUCCESS_MARK, DONE),
            Tone::Warning => (WARNING_MARK, WARNING),
        };

        self.print(marked_lines(mark, style, FRAME_SIDE, text))
    }

    fn note(&mut self, title: &str, lines: &[String]) -> Result<(), SetupError> {
        self.leave_gap()?;
        self.print(note_lines(title, lines, terminal_width()))
    }

    fn ask(
        &mut self,
        question: Question<'_>,
        initial: &str,
        check: impl Fn(&str) -> Result<String, String>,
    ) -> Result<String, SetupError> {
        let answer = self.read_field(question, initial, None, false, check)?;
        self.print_answered(question.title, &answer)?;

        Ok(answer)
    }

    fn ask_secret(&mut self, question: Question<'_>, saved: Option<&str>, missing: &str) -> Result<String, SetupError> {
        let placeholder = saved.map(|_| SAVED_SECRET_HINT);
        let answer = self.read_field(question, "", placeholder, true, |answer| match (answer, saved) {
            ("", Some(saved)) => Ok(saved.to_owned()),
            ("", None) => Err(missing.to_owned()),
            (answer, _) => Ok(answer.to_owned()),
        })?;
        let masked = SECRET_MASK.to_string().repeat(ANSWERED_SECRET_LENGTH);
        self.print_answered(question.title, &masked)?;

        Ok(answer)
    }

    fn choose(&mut self, question: Question<'_>, choices: &[&str], initial: usize) -> Result<usize, SetupError> {
        self.leave_gap()?;
        let rows = question_lines(question, terminal_width()).len() + choices.len() + 1;
        let mut screen = InlineScreen::open(rows as u16).map_err(SetupError::Terminal)?;
        let last = choices.len().saturating_sub(1);
        let mut picked = initial.min(last);
        loop {
            screen
                .draw(|width| {
                    let mut lines = question_lines(question, width);
                    lines.extend(choices.iter().enumerate().map(|(index, choice)| {
                        let side = Span::styled(format!("{FRAME_SIDE}  "), ACTIVE);
                        if index == picked {
                            Line::from(vec![
                                side,
                                Span::styled(format!("{PICKED_MARK} "), DONE),
                                Span::raw((*choice).to_owned()),
                            ])
                        } else {
                            Line::from(vec![side, Span::styled(format!("{UNPICKED_MARK} {choice}"), DIMMED)])
                        }
                    }));
                    lines.push(Line::styled(FRAME_END, ACTIVE));
                    (lines, None)
                })
                .map_err(SetupError::Terminal)?;

            let Event::Key(key) = screen.read_event().map_err(SetupError::Terminal)? else {
                continue;
            };
            match key.code {
                KeyCode::Up | KeyCode::Left | KeyCode::Char('k') => picked = picked.checked_sub(1).unwrap_or(last),
                KeyCode::Down | KeyCode::Right | KeyCode::Tab | KeyCode::Char('j') => {
                    picked = if picked == last { 0 } else { picked + 1 };
                }
                _ => match apply_key(&mut TextField::default(), key) {
                    KeyOutcome::Edited => {}
                    KeyOutcome::Stopped => return Err(SetupError::Stopped),
                    KeyOutcome::Answered => break,
                },
            }
        }
        drop(screen);
        self.print_answered(question.title, choices[picked])?;

        Ok(picked)
    }

    async fn wait<T>(&mut self, what: &str, work: impl Future<Output = T>) -> Result<T, SetupError> {
        self.leave_gap()?;
        let mut screen = InlineScreen::open(1).map_err(SetupError::Terminal)?;
        let mut work = pin!(work);
        for step in SPINNER.iter().cycle() {
            screen
                .draw(|_| {
                    let line = Line::from(vec![
                        Span::styled(format!("{step}  "), ACTIVE),
                        Span::raw(format!("{what}…")),
                    ]);
                    (vec![line], None)
                })
                .map_err(SetupError::Terminal)?;
            if let Ok(done) = tokio::time::timeout(SPINNER_STEP, &mut work).await {
                self.is_after_line = true;
                return Ok(done);
            }
            while screen.has_event().map_err(SetupError::Terminal)? {
                let event = screen.read_event().map_err(SetupError::Terminal)?;
                if let Event::Key(key) = event
                    && apply_key(&mut TextField::default(), key) == KeyOutcome::Stopped
                {
                    return Err(SetupError::Stopped);
                }
            }
        }

        Ok(work.await)
    }
}

fn terminal_width() -> u16 {
    size().map_or(DEFAULT_WIDTH, |(width, _)| width)
}

/// `text` after a mark, with `side` before each line it goes on in.
fn marked_lines(mark: &str, style: ratatui::style::Style, side: &str, text: &str) -> Vec<Line<'static>> {
    wrap_text(text, terminal_width().saturating_sub(GUTTER_WIDTH))
        .into_iter()
        .enumerate()
        .map(|(index, line)| {
            let start = if index == 0 {
                Span::styled(format!("{mark}  "), style)
            } else {
                Span::styled(format!("{side}  "), FRAME)
            };
            Line::from(vec![start, Span::raw(line)])
        })
        .collect()
}
