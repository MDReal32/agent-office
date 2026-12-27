use std::collections::BTreeMap;
use std::fmt::Write;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::Path;

use sha2::{Digest, Sha256};

/// Everything a folder holds as one line an entry: its kind, rights, time of change and content.
pub fn folder_snapshot(folder: &Path) -> BTreeMap<String, String> {
    let mut entries = BTreeMap::new();
    add_entry(folder, folder, &mut entries);

    entries
}

fn add_entry(root: &Path, path: &Path, entries: &mut BTreeMap<String, String>) {
    let metadata = path.symlink_metadata().unwrap();
    let mut described = format!(
        "{:o} {}.{}",
        metadata.permissions().mode(),
        metadata.mtime(),
        metadata.mtime_nsec()
    );
    if metadata.is_symlink() {
        write!(described, " -> {}", path.read_link().unwrap().display()).unwrap();
    } else if metadata.is_file() {
        write!(
            described,
            " {}",
            hex::encode(Sha256::digest(std::fs::read(path).unwrap()))
        )
        .unwrap();
    }
    entries.insert(
        path.strip_prefix(root).unwrap().to_string_lossy().into_owned(),
        described,
    );
    if metadata.is_dir() {
        for entry in std::fs::read_dir(path).unwrap() {
            add_entry(root, &entry.unwrap().path(), entries);
        }
    }
}

/// Every entry that isn't the same in both, as it was and as it is.
pub fn differences(before: &BTreeMap<String, String>, after: &BTreeMap<String, String>) -> Vec<String> {
    before
        .keys()
        .chain(after.keys().filter(|entry| !before.contains_key(*entry)))
        .filter(|entry| before.get(*entry) != after.get(*entry))
        .map(|entry| format!("{entry}: {:?} -> {:?}", before.get(entry), after.get(entry)))
        .collect()
}
