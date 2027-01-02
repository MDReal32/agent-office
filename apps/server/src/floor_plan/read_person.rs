use std::path::Path;

use super::checked_person::checked_person;
use super::floor_plan_error::FloorPlanError;
use super::person::Person;
use super::person_frontmatter::PersonFrontmatter;
use super::read_frontmatter::read_frontmatter;

/// The person a markdown file's frontmatter names under `person`, or None when the file or the block
/// is missing, such as for Claude Code's own agents. A block that is there but malformed fails loudly.
pub fn read_person(path: &Path) -> Result<Option<Person>, FloorPlanError> {
    if !path.exists() {
        return Ok(None);
    }
    let markdown = std::fs::read_to_string(path).map_err(|source| FloorPlanError::Read {
        path: path.to_path_buf(),
        source,
    })?;
    let invalid = |reason: String| FloorPlanError::PersonFileInvalid {
        path: path.to_path_buf(),
        reason,
    };
    let frontmatter: PersonFrontmatter = serde_norway::from_value(read_frontmatter(&markdown).map_err(invalid)?)
        .map_err(|error| invalid(error.to_string()))?;

    frontmatter.person.map(checked_person).transpose().map_err(invalid)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::read_person;
    use crate::floor_plan::floor_plan_error::FloorPlanError;
    use crate::floor_plan::gender::Gender;
    use crate::floor_plan::hair_style::HairStyle;

    const LOOK_JSON: &str = r##"{"skin": "#c98e64", "hair": "short", "hairColor": "#1c1410", "top": "#0f766e", "bottom": "#1e293b", "glasses": false, "beard": true}"##;

    fn write_agent_file(directory: &Path, frontmatter: &str) -> std::path::PathBuf {
        let path = directory.join("po-proxy.md");
        std::fs::write(
            &path,
            format!("---\nname: po-proxy\n{frontmatter}---\n\nYou are the PO proxy.\n"),
        )
        .unwrap();
        path
    }

    #[test]
    fn reads_the_person_block_with_its_look_written_as_json() {
        let directory = tempfile::tempdir().unwrap();
        let path = write_agent_file(
            directory.path(),
            &format!("person:\n  name: Rashad\n  gender: male\n  look: {LOOK_JSON}\n"),
        );

        let person = read_person(&path).unwrap().unwrap();

        assert_eq!(person.name, "Rashad");
        assert_eq!(person.gender, Gender::Male);
        assert_eq!(person.look.hair, HairStyle::Short);
        assert_eq!(person.look.hair_color, "#1c1410");
        assert!(person.look.beard);
    }

    #[test]
    fn gives_none_for_a_file_with_no_person_block_or_no_file() {
        let directory = tempfile::tempdir().unwrap();

        assert_eq!(read_person(&write_agent_file(directory.path(), "")).unwrap(), None);
        assert_eq!(read_person(&directory.path().join("Explore.md")).unwrap(), None);
    }

    #[test]
    fn fails_on_a_person_block_with_a_look_it_cannot_draw() {
        let directory = tempfile::tempdir().unwrap();
        let path = write_agent_file(
            directory.path(),
            &format!(
                "person:\n  name: Rashad\n  gender: male\n  look: {}\n",
                LOOK_JSON.replace("\"short\"", "\"mohawk\"")
            ),
        );

        assert!(matches!(
            read_person(&path),
            Err(FloorPlanError::PersonFileInvalid { .. })
        ));
    }
}
