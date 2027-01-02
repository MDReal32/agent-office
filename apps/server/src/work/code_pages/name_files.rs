const NAMED_FILES: usize = 5;

/// The first five files in backticks, and how many more there are.
pub fn name_files(files: &[String]) -> String {
    let named: Vec<String> = files.iter().take(NAMED_FILES).map(|file| format!("`{file}`")).collect();
    let named = named.join(", ");

    match files.len().saturating_sub(NAMED_FILES) {
        0 => named,
        rest => format!("{named} and {rest} more"),
    }
}

#[cfg(test)]
mod tests {
    use super::name_files;

    fn files(count: usize) -> Vec<String> {
        (1..=count).map(|number| format!("src/{number}.rs")).collect()
    }

    #[test]
    fn names_up_to_five_files() {
        assert_eq!(name_files(&files(1)), "`src/1.rs`");
        assert_eq!(
            name_files(&files(5)),
            "`src/1.rs`, `src/2.rs`, `src/3.rs`, `src/4.rs`, `src/5.rs`"
        );
    }

    #[test]
    fn counts_the_files_after_the_fifth() {
        assert_eq!(
            name_files(&files(8)),
            "`src/1.rs`, `src/2.rs`, `src/3.rs`, `src/4.rs`, `src/5.rs` and 3 more"
        );
    }

    #[test]
    fn names_nothing_for_no_files() {
        assert_eq!(name_files(&[]), "");
    }
}
