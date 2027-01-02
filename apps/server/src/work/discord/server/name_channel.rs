/// A project's name as Discord writes the names of text channels: in lowercase, with dashes for spaces
/// and without other marks.
pub fn name_channel(project: &str) -> String {
    let marked: String = project
        .to_lowercase()
        .chars()
        .map(|character| match character {
            '-' | '_' => character,
            _ if character.is_alphanumeric() => character,
            _ => '-',
        })
        .collect();

    marked
        .split('-')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

#[cfg(test)]
mod tests {
    use super::name_channel;

    #[test]
    fn writes_a_name_as_discord_does() {
        for (project, channel) in [
            ("shop", "shop"),
            ("Example Shop", "example-shop"),
            ("shop.web/v2", "shop-web-v2"),
            ("-Shop_1-", "shop_1"),
        ] {
            assert_eq!(name_channel(project), channel);
        }
    }
}
