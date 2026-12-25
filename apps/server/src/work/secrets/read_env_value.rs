/// The value of `name` in the text of an `.env` file.
pub fn read_env_value(text: &str, name: &str) -> Option<String> {
    text.lines().rev().find_map(|line| {
        let line = line.trim();
        let (key, value) = line.strip_prefix("export ").unwrap_or(line).split_once('=')?;
        if key.trim() != name {
            return None;
        }
        let value = value.trim();
        let quoted = ['"', '\'']
            .iter()
            .find_map(|&quote| value.strip_prefix(quote)?.split_once(quote).map(|(inside, _)| inside));
        let value = quoted.unwrap_or_else(|| value.split(" #").next().unwrap_or_default().trim());

        (!value.is_empty()).then(|| value.to_owned())
    })
}

#[cfg(test)]
mod tests {
    use super::read_env_value;

    #[test]
    fn reads_one_value_and_no_other() {
        let text = "# DISCORD_BOT_TOKEN=old\nexport DISCORD_BOT_TOKEN=\"a b=c\" # the bot\nEMPTY=\nPLAIN=1 # one\n";

        assert_eq!(read_env_value(text, "DISCORD_BOT_TOKEN").unwrap(), "a b=c");
        assert_eq!(read_env_value(text, "PLAIN").unwrap(), "1");
        assert_eq!(read_env_value(text, "EMPTY"), None);
        assert_eq!(read_env_value(text, "BOT_TOKEN"), None);
    }
}
