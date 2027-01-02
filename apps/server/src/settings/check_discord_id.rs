/// Checks the id Discord gives a user or a server, a long number.
pub fn check_discord_id(value: &str) -> Result<String, &'static str> {
    let id = value.trim();
    if !id.bytes().all(|byte| byte.is_ascii_digit()) || id.parse::<u64>().unwrap_or_default() == 0 {
        return Err("Give the id, a long number. In Discord, turn on Developer Mode, then right-click and copy it.");
    }

    Ok(id.to_owned())
}

#[cfg(test)]
mod tests {
    use super::check_discord_id;

    #[test]
    fn takes_a_number_and_nothing_else() {
        assert_eq!(
            check_discord_id(" 80351110224678912 ").as_deref(),
            Ok("80351110224678912")
        );
        for value in ["", "0", "-5", "+5", "somebody", "12 34"] {
            assert!(check_discord_id(value).is_err(), "{value}");
        }
    }
}
