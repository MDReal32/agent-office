use std::path::Path;

/// Whether the text takes in another file with `@path`, which reads from where the text lies.
pub fn has_import(text: &str, root: &Path) -> bool {
    text.split_whitespace()
        .filter_map(|word| word.trim_start_matches(['(', '`', '"']).strip_prefix('@'))
        .map(|path| path.trim_end_matches(['.', ',', ';', ':', ')', '`', '"']))
        .any(|path| path.starts_with('~') || (!path.is_empty() && root.join(path).exists()))
}
