const MARKED_STARTS: [char; 9] = ['"', '\'', '|', '>', '[', '{', '&', '*', '!'];

/// The YAML with every top setting's plain text in quotes that has a colon YAML would stumble over, as in
/// `description: What people see: pages, texts`. Claude Code reads agent files written that way, so many are.
pub fn quote_plain_values(yaml: &str) -> String {
    let quoted: Vec<String> = yaml.lines().map(quote_plain_value).collect();

    quoted.join("\n")
}

fn quote_plain_value(line: &str) -> String {
    let Some((name, value)) = line.split_once(": ") else {
        return line.to_owned();
    };
    let value = value.trim();
    let is_setting = !name.is_empty() && !name.starts_with([' ', '\t', '#', '-']);
    let has_colon = value.contains(": ") || value.ends_with(':');
    if !is_setting || !has_colon || value.starts_with(MARKED_STARTS) {
        return line.to_owned();
    }

    format!("{name}: {}", serde_json::Value::String(value.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::quote_plain_values;

    #[test]
    fn quotes_only_plain_text_with_a_colon_of_a_top_setting() {
        let yaml = "name: qa
description: Say \"hi\": then test, e.g.:
tools: [Read, \"Bash(a: b)\"]
person:
  name: Aysel: the first
effort: high";

        assert_eq!(
            quote_plain_values(yaml),
            "name: qa
description: \"Say \\\"hi\\\": then test, e.g.:\"
tools: [Read, \"Bash(a: b)\"]
person:
  name: Aysel: the first
effort: high"
        );
    }
}
