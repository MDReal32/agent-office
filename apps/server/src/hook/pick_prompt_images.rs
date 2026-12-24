use std::path::Path;

use serde_json::{Map, Value};
use tokio::time::{Instant, sleep};

use super::constants::{PROMPT_ENTRY_POLL, PROMPT_ENTRY_WAIT, PROMPT_EVENT, PROMPT_TAIL_BYTES};
use super::find_prompt_entry::find_prompt_entry;
use super::images_of_entry::images_of_entry;
use super::read_file_tail::read_file_tail;
use super::transcript_entries::transcript_entries;

/// The images a person sent with a prompt, which the hook's input leaves out, read from the prompt's
/// entry in the transcript once Claude Code has written it. Nothing for a prompt without images, a
/// subagent, or another hook event.
pub async fn pick_prompt_images(hook_input: &Map<String, Value>) -> std::io::Result<Map<String, Value>> {
    let text_of = |field: &str| hook_input.get(field).and_then(Value::as_str);
    let is_prompt = text_of("hook_event_name") == Some(PROMPT_EVENT) && text_of("agent_id").is_none();
    let Some(transcript) = text_of("transcript_path").map(Path::new).filter(|_| is_prompt) else {
        return Ok(Map::new());
    };

    let deadline = Instant::now() + PROMPT_ENTRY_WAIT;
    let mut read_size = None;
    loop {
        let size = std::fs::metadata(transcript).map(|file| file.len()).ok();
        if size != read_size {
            read_size = size;
            let tail = read_file_tail(transcript, PROMPT_TAIL_BYTES)?;
            if let Some(entry) = find_prompt_entry(transcript_entries(&tail), hook_input) {
                let images = images_of_entry(&entry);
                let images = (!images.is_empty()).then(|| ("prompt_images".to_owned(), Value::Array(images)));
                return Ok(images.into_iter().collect());
            }
        }
        if Instant::now() >= deadline {
            return Ok(Map::new());
        }

        sleep(PROMPT_ENTRY_POLL).await;
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::pick_prompt_images;

    fn image(media_type: &str, data: &str) -> Value {
        json!({ "type": "image", "source": { "type": "base64", "media_type": media_type, "data": data } })
    }

    fn prompt(prompt_id: Option<&str>, text: &str, image: Value) -> Value {
        json!({
            "type": "user",
            "promptId": prompt_id,
            "message": { "content": [image, { "type": "text", "text": text }] }
        })
    }

    async fn pick(entries: &[Value], hook_input: Value) -> Value {
        let folder = tempfile::tempdir().unwrap();
        let transcript = folder.path().join("transcript.jsonl");
        let lines: Vec<String> = entries.iter().map(Value::to_string).collect();
        std::fs::write(&transcript, lines.join("\n") + "\n").unwrap();
        let mut hook_input = hook_input.as_object().unwrap().clone();
        hook_input.insert("transcript_path".to_owned(), json!(transcript));

        Value::Object(pick_prompt_images(&hook_input).await.unwrap())
    }

    fn submitted(prompt_id: Option<&str>) -> Value {
        json!({ "hook_event_name": "UserPromptSubmit", "prompt_id": prompt_id, "prompt": "Look at this" })
    }

    #[tokio::test]
    async fn finds_the_images_of_the_prompt_it_was_given_that_the_office_keeps() {
        let mut latest = prompt(Some("prompt-2"), "Look at this", image("image/png", "bmV3"));
        let blocks = latest["message"]["content"].as_array_mut().unwrap();
        blocks.push(image("image/bmp", "Ym1w"));
        let entries = [prompt(Some("prompt-1"), "Earlier", image("image/png", "b2xk")), latest];

        assert_eq!(
            pick(&entries, submitted(Some("prompt-2"))).await,
            json!({ "prompt_images": [{ "mediaType": "image/png", "data": "bmV3" }] })
        );
    }

    #[tokio::test]
    async fn finds_an_image_of_several_megabytes() {
        let data = "QUJD".repeat(1_000_000);
        let entries = [prompt(Some("prompt-1"), "Look at this", image("image/png", &data))];

        let picked = pick(&entries, submitted(Some("prompt-1"))).await;

        assert_eq!(picked["prompt_images"][0]["data"].as_str().unwrap().len(), data.len());
    }

    #[tokio::test]
    async fn matches_the_prompt_by_its_text_when_claude_code_gives_no_id() {
        let entries = [prompt(None, "Look at this", image("image/jpeg", "anBn"))];

        assert_eq!(
            pick(&entries, submitted(None)).await,
            json!({ "prompt_images": [{ "mediaType": "image/jpeg", "data": "anBn" }] })
        );
    }

    #[tokio::test(start_paused = true)]
    async fn gives_up_on_a_prompt_that_is_never_written_and_skips_subagents_and_other_events() {
        let entries = [prompt(Some("prompt-1"), "Earlier", image("image/png", "b2xk"))];
        let mut subagent = submitted(Some("prompt-1"));
        subagent["agent_id"] = json!("agent-1");

        assert_eq!(pick(&entries, submitted(Some("prompt-2"))).await, json!({}));
        assert_eq!(pick(&entries, subagent).await, json!({}));
        assert_eq!(
            pick(
                &entries,
                json!({ "hook_event_name": "PreToolUse", "prompt_id": "prompt-1" })
            )
            .await,
            json!({})
        );
    }
}
