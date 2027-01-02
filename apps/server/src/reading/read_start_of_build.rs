use std::fs::File;
use std::io::{BufRead, BufReader, ErrorKind};
use std::path::Path;

use jiff::Timestamp;

use crate::hook::conversation_entry::conversation_entry;
use crate::hook::is_person_prompt::is_person_prompt;
use crate::hook::text_blocks_of_entry::text_blocks_of_entry;
use crate::work::prompts::constants::BUILD_PROMPT_OPENING;

/// When a builder's transcript was begun, read up to its first prompt, or `None` when the first prompt
/// isn't a build step's brief. A brief with no time before it can't be placed on a day and is an error.
pub fn read_start_of_build(file: &Path) -> std::io::Result<Option<Timestamp>> {
    let mut started = None;
    for line in BufReader::new(File::open(file)?).lines() {
        let Some(entry) = conversation_entry(&line?) else {
            continue;
        };
        started = started.or_else(|| entry["timestamp"].as_str()?.parse::<Timestamp>().ok());
        if !is_person_prompt(&entry) {
            continue;
        }
        if !text_blocks_of_entry(&entry).starts_with(BUILD_PROMPT_OPENING) {
            return Ok(None);
        }

        return started.map(Some).ok_or_else(|| ErrorKind::InvalidData.into());
    }

    Ok(None)
}
