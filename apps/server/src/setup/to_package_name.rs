const FALLBACK_NAME: &str = "workspace";

/// A folder's name as an npm package name: lowercase, with what npm doesn't allow turned into hyphens.
pub fn to_package_name(folder_name: &str) -> String {
    let mut name = String::new();
    for character in folder_name.to_lowercase().chars() {
        if character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-') {
            name.push(character);
        } else if !name.ends_with('-') {
            name.push('-');
        }
    }
    let name = name.trim_start_matches(['.', '_', '-']);

    if name.is_empty() { FALLBACK_NAME } else { name }.to_owned()
}

#[cfg(test)]
mod tests {
    use super::to_package_name;

    #[test]
    fn turns_a_folder_name_into_one_npm_allows() {
        assert_eq!(to_package_name("My  Office"), "my-office");
        assert_eq!(to_package_name(".config_2"), "config_2");
        assert_eq!(to_package_name("офис"), "workspace");
        assert_eq!(to_package_name(""), "workspace");
    }
}
