use std::path::Path;

use super::add_missing_submodule::add_missing_submodule;
use super::check_repository::check_repository;
use super::constants::{MIGRATE, MIGRATE_CHOICES, MIGRATE_QUESTION, STAY};
use super::create_home_or_put_back::create_home_or_put_back;
use super::folder_kind::FolderKind;
use super::look_at_folder::look_at_folder;
use super::migrate_or_put_back::migrate_or_put_back;
use super::multirepo_error::MultirepoError;
use super::open_migrated_office::open_migrated_office;
use super::put_back_unfinished::put_back_unfinished;
use crate::cli::start_logging::start_logging;
use crate::launch::check_setup_finished::check_setup_finished;
use crate::launch::launch_error::LaunchError;
use crate::launch::launch_options::LaunchOptions;
use crate::launch::open_office::open_office;
use crate::launch::start_office::start_office;
use crate::launch::wait_for_hangup::wait_for_hangup;
use crate::programs::program_runner::ProgramRunner;
use crate::programs::run_program::run_program;
use crate::settings::environment::Environment;
use crate::settings::read_environment::read_environment;
use crate::setup::prompter::Prompter;
use crate::setup::question::Question;
use crate::setup::setup_error::SetupError;
use crate::setup::setup_in_terminal::setup_in_terminal;
use crate::setup::terminal::has_terminal::has_terminal;
use crate::setup::terminal::terminal_prompter::TerminalPrompter;
use crate::setup::tone::Tone;
use crate::workspace::office_layout::OfficeLayout;

const TITLE: &str = "Agent office";

/// `agent-office --multirepo`: runs the office of the home it is started in, makes an empty folder one,
/// or asks once whether to move the repository it is started in into one. Answers whether it came as
/// far as the person wanted; when setup was stopped, that was already said.
pub async fn start_multirepo(options: LaunchOptions) -> Result<bool, MultirepoError> {
    let environment = read_environment();
    let programs = ProgramRunner::new(|program, args, directory| Box::pin(run_program(program, args, directory)));
    let directory = std::env::current_dir()
        .and_then(|directory| directory.canonicalize())
        .map_err(LaunchError::CurrentDirectory)?;
    if let Some(root) = put_back_unfinished(&directory)? {
        println!(
            "An earlier migration of {} was cut short. Everything there is back as it was before it.",
            root.display()
        );
    }

    match look_at_folder(&directory).await? {
        FolderKind::Home(home) => start_home(&home, &environment, &programs, options).await,
        FolderKind::Empty(root) | FolderKind::Repository(root) if !has_terminal() => {
            Err(MultirepoError::NoTerminal(root))
        }
        FolderKind::Empty(root) => {
            let home = create_home_or_put_back(&root, &environment, &programs).await?;
            println!(
                "{} is an office home now: a git repository with office.yml, .gitignore, .state/ and repos/.",
                root.display()
            );

            start_home(&home, &environment, &programs, options).await
        }
        FolderKind::Repository(root) => {
            ask_and_migrate(&root, &environment, &programs, options).await?;

            Ok(true)
        }
        FolderKind::Other(root) => Err(MultirepoError::NotARepository(root)),
    }
}

/// A home that was never set up is set up first when there is someone to ask. Answers whether it was.
async fn start_home(
    home: &OfficeLayout,
    environment: &Environment,
    programs: &ProgramRunner,
    options: LaunchOptions,
) -> Result<bool, MultirepoError> {
    let is_unfinished = matches!(
        check_setup_finished(home, environment),
        Err(LaunchError::SetupUnfinished(_))
    );
    if is_unfinished && has_terminal() && !setup_in_terminal().await? {
        println!("The office home stays. Run `agent-office --multirepo` there again to set it up.");
        return Ok(false);
    }
    start_logging();
    if let Err(error) = add_missing_submodule(home, programs).await {
        tracing::warn!(%error, "the project couldn't be added to the home as a submodule");
    }

    tokio::select! {
        ran = open_office(home, environment, options, || Ok(())) => ran?,
        () = wait_for_hangup() => {}
    }

    Ok(true)
}

async fn ask_and_migrate(
    root: &Path,
    environment: &Environment,
    programs: &ProgramRunner,
    options: LaunchOptions,
) -> Result<(), MultirepoError> {
    check_repository(root, environment, programs).await?;
    let mut prompter = TerminalPrompter::open(TITLE)?;
    let hint = format!(
        "Everything in {} moves into repos/ there, .git and .env too. If a step fails, it all goes back.",
        root.display()
    );
    let question = Question {
        title: MIGRATE_QUESTION,
        hint: &hint,
    };
    let answer = match prompter.choose(question, &MIGRATE_CHOICES, STAY) {
        Err(SetupError::Stopped) => return Err(MultirepoError::NotAnswered),
        answer => answer?,
    };
    if answer != MIGRATE {
        prompter.finish("Nothing was changed. The office starts as ever.")?;
        start_logging();
        return Ok(start_office(options).await?);
    }

    let migrated = migrate_or_put_back(root, environment, programs, |said| Ok(prompter.say(Tone::Info, said)?)).await;
    let migrated = match migrated {
        Ok(migrated) => migrated,
        Err(error) => {
            prompter.stop("The repository didn't move into an office home.")?;
            return Err(error);
        }
    };
    if !migrated.can_start {
        prompter.finish(
            "The repository is in its office home now. Run `agent-office setup` there, then start the office.",
        )?;
        return Ok(());
    }
    prompter.finish("The repository is in its office home now. Starting the office.")?;
    start_logging();

    open_migrated_office(migrated, environment, options).await
}
