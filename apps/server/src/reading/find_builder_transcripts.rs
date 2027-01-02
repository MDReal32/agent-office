use std::path::Path;

use super::builder_transcript::BuilderTranscript;
use super::find_project_clones::find_project_clones;
use super::find_session_project::find_session_project;
use super::found_transcripts::FoundTranscripts;
use super::list_folders::list_folders;
use super::list_sessions::list_sessions;
use super::read_start_of_build::read_start_of_build;
use super::reading_error::ReadingError;
use crate::claude::constants::CLAUDE_PROJECTS_DIRECTORY;
use crate::claude::find_claude_config_directory::find_claude_config_directory;
use crate::settings::environment::Environment;

/// The transcripts Claude Code keeps, in the configuration `environment` names, of the builder runs in
/// the clones of each project under the office's work folder, also of clones merged and gone since: the
/// sessions whose first prompt opens as a build step's brief does. A subagent's transcript is left out.
pub fn find_builder_transcripts(
    work_directory: &Path,
    environment: &Environment,
) -> Result<FoundTranscripts, ReadingError> {
    let session_folders = find_claude_config_directory(environment)
        .filter(|folder| folder.is_dir())
        .ok_or(ReadingError::NoClaudeConfiguration)?
        .join(CLAUDE_PROJECTS_DIRECTORY);
    let projects = find_project_clones(work_directory);
    let mut found = FoundTranscripts::default();
    for (project, folder) in list_folders(&session_folders)
        .into_iter()
        .filter_map(|folder| Some((find_session_project(&folder, &projects)?, folder)))
    {
        for file in list_sessions(&folder) {
            match read_start_of_build(&file) {
                Ok(Some(started)) => found.transcripts.push(BuilderTranscript {
                    project: project.clone(),
                    file,
                    started,
                }),
                Ok(None) => {}
                Err(_) => found.unreadable += 1,
            }
        }
    }
    found
        .transcripts
        .sort_by(|one, other| (&one.project, one.started).cmp(&(&other.project, other.started)));

    Ok(found)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use serde_json::{Value, json};

    use super::find_builder_transcripts;
    use crate::claude::claude_project_folder_name::claude_project_folder_name;
    use crate::reading::builder_transcript::BuilderTranscript;
    use crate::reading::reading_error::ReadingError;
    use crate::settings::environment::Environment;
    use crate::work::prompts::constants::BUILD_PROMPT_OPENING;

    struct Office {
        _folder: tempfile::TempDir,
        work: PathBuf,
        sessions: PathBuf,
        environment: Environment,
    }

    fn open_office(projects: &[&str]) -> Office {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path().canonicalize().unwrap();
        let work = root.join("work");
        for project in projects {
            fs::create_dir_all(work.join(project).join("tasks").join("shared")).unwrap();
        }
        let config = root.join("claude");
        let sessions = config.join("projects");
        fs::create_dir_all(&sessions).unwrap();

        Office {
            _folder: folder,
            work,
            sessions,
            environment: Environment::from([("CLAUDE_CONFIG_DIR".to_owned(), config.to_string_lossy().into_owned())]),
        }
    }

    fn session_folder(office: &Office, clone: &Path) -> PathBuf {
        office.sessions.join(claude_project_folder_name(clone))
    }

    fn write_session(folder: &Path, name: &str, entries: &[Value]) -> PathBuf {
        fs::create_dir_all(folder).unwrap();
        let file = folder.join(name);
        let lines: Vec<String> = entries.iter().map(Value::to_string).collect();
        fs::write(&file, lines.join("\n")).unwrap();

        file
    }

    fn prompt(content: Value, timestamp: &str) -> Value {
        json!({ "type": "user", "message": { "role": "user", "content": content }, "timestamp": timestamp })
    }

    fn brief(title: &str) -> Value {
        json!(format!("{BUILD_PROMPT_OPENING} {title}\n\nUse the drawer."))
    }

    fn transcript(project: &str, file: PathBuf, started: &str) -> BuilderTranscript {
        BuilderTranscript {
            project: project.to_owned(),
            file,
            started: started.parse().unwrap(),
        }
    }

    #[test]
    fn keeps_only_sessions_of_the_offices_clones_whose_first_prompt_opens_as_a_builders_brief() {
        let office = open_office(&["shop"]);
        let shared = session_folder(&office, &office.work.join("shop/tasks/shared"));
        let merged = session_folder(&office, &office.work.join("shop/tasks/12-build"));
        let build = write_session(
            &shared,
            "build.jsonl",
            &[
                json!({ "type": "file-history-snapshot", "snapshot": {} }),
                json!({ "type": "user", "isMeta": true, "message": { "content": "Caveat." }, "timestamp": "2026-12-20T08:59:59Z" }),
                prompt(brief("Show the list"), "2026-12-20T09:00:00Z"),
            ],
        );
        let fix = write_session(
            &merged,
            "fix.jsonl",
            &[prompt(
                json!([{ "type": "text", "text": format!("{BUILD_PROMPT_OPENING} Fix it") }]),
                "2026-12-21T10:00:00Z",
            )],
        );
        write_session(
            &shared,
            "review.jsonl",
            &[prompt(
                json!("Review the change on your branch."),
                "2026-12-20T11:00:00Z",
            )],
        );
        write_session(
            &shared,
            "later.jsonl",
            &[
                prompt(json!("What is the list for?"), "2026-12-20T12:00:00Z"),
                prompt(brief("Show the list"), "2026-12-20T12:01:00Z"),
            ],
        );
        write_session(
            &shared.join("build/subagents"),
            "agent-1.jsonl",
            &[prompt(brief("Look"), "2026-12-20T09:01:00Z")],
        );
        write_session(
            &shared,
            "build.txt",
            &[prompt(brief("Show the list"), "2026-12-20T09:00:00Z")],
        );
        write_session(
            &office.sessions.join("-elsewhere-shop-tasks-shared"),
            "other.jsonl",
            &[prompt(brief("Show the list"), "2026-12-20T09:00:00Z")],
        );

        let found = find_builder_transcripts(&office.work, &office.environment).unwrap();

        assert_eq!(
            found.transcripts,
            vec![
                transcript("shop", build, "2026-12-20T08:59:59Z"),
                transcript("shop", fix, "2026-12-21T10:00:00Z"),
            ]
        );
        assert_eq!(found.unreadable, 0);
    }

    #[test]
    fn gives_a_session_to_the_project_whose_clones_folder_fits_it_best() {
        let office = open_office(&["shop", "shop-tasks"]);
        let clone = office.work.join("shop-tasks/tasks/shared");
        let file = write_session(
            &session_folder(&office, &clone),
            "build.jsonl",
            &[prompt(brief("Show the list"), "2026-12-20T09:00:00Z")],
        );

        let found = find_builder_transcripts(&office.work, &office.environment).unwrap();

        assert_eq!(
            found.transcripts,
            vec![transcript("shop-tasks", file, "2026-12-20T09:00:00Z")]
        );
    }

    #[test]
    fn finds_a_session_whose_folder_name_claude_code_cut() {
        let project = "p".repeat(190);
        let office = open_office(&[&project]);
        let clone = office.work.join(&project).join("tasks/shared");
        let name = claude_project_folder_name(&clone);
        assert!(name.len() > 200);
        let file = write_session(
            &office.sessions.join(format!("{}-1a2b3c", &name[..200])),
            "build.jsonl",
            &[prompt(brief("Show the list"), "2026-12-20T09:00:00Z")],
        );

        let found = find_builder_transcripts(&office.work, &office.environment).unwrap();

        assert_eq!(
            found.transcripts,
            vec![transcript(&project, file, "2026-12-20T09:00:00Z")]
        );
    }

    #[test]
    fn skips_and_counts_a_transcript_that_cant_be_read() {
        let office = open_office(&["shop"]);
        let shared = session_folder(&office, &office.work.join("shop/tasks/shared"));
        fs::create_dir_all(&shared).unwrap();
        fs::write(
            shared.join("broken.jsonl"),
            b"{\"type\":\"user\",\"message\":{\"content\":\"\xff\"}}",
        )
        .unwrap();
        write_session(
            &shared,
            "undated.jsonl",
            &[json!({ "type": "user", "message": { "content": brief("Show the list") } })],
        );
        let file = write_session(
            &shared,
            "build.jsonl",
            &[prompt(brief("Show the list"), "2026-12-20T09:00:00Z")],
        );

        let found = find_builder_transcripts(&office.work, &office.environment).unwrap();

        assert_eq!(
            found.transcripts,
            vec![transcript("shop", file, "2026-12-20T09:00:00Z")]
        );
        assert_eq!(found.unreadable, 2);
    }

    #[test]
    fn finds_nothing_when_the_office_has_no_work_folder_or_claude_code_no_sessions() {
        let office = open_office(&[]);
        fs::remove_dir(&office.sessions).unwrap();

        let found = find_builder_transcripts(&office.work, &office.environment).unwrap();

        assert!(found.transcripts.is_empty());
        assert_eq!(found.unreadable, 0);
    }

    #[test]
    fn refuses_when_claude_codes_configuration_folder_isnt_there() {
        let office = open_office(&["shop"]);
        let missing = Environment::from([(
            "CLAUDE_CONFIG_DIR".to_owned(),
            office.work.join("none").to_string_lossy().into_owned(),
        )]);

        assert!(matches!(
            find_builder_transcripts(&office.work, &Environment::new()),
            Err(ReadingError::NoClaudeConfiguration)
        ));
        assert!(matches!(
            find_builder_transcripts(&office.work, &missing),
            Err(ReadingError::NoClaudeConfiguration)
        ));
    }
}
