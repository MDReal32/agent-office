/// The field serde names between backticks after `prefix`, as in "missing field `paths`".
pub fn read_quoted_field<'a>(message: &'a str, prefix: &str) -> Option<&'a str> {
    let rest = message.strip_prefix(prefix)?;
    rest.split_once('`').map(|(name, _)| name)
}
