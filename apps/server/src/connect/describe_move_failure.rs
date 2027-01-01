use std::io::{Error, ErrorKind};

/// Says in plain words why a folder couldn't be moved. The system's own words, with the paths it was given and
/// its error's number, are for the log.
pub fn describe_move_failure(error: &Error) -> &'static str {
    match error.kind() {
        ErrorKind::PermissionDenied => "the office isn't allowed to change one of these folders",
        ErrorKind::ReadOnlyFilesystem => "the disk they are on can only be read",
        ErrorKind::StorageFull | ErrorKind::QuotaExceeded => "this machine's disk is full",
        ErrorKind::CrossesDevices => "they are on different disks",
        _ => "the office's log says why",
    }
}

#[cfg(test)]
mod tests {
    use std::io::{Error, ErrorKind};

    use super::describe_move_failure;

    #[test]
    fn says_why_in_plain_words_and_not_what_the_system_said() {
        for (kind, said) in [
            (ErrorKind::PermissionDenied, "isn't allowed to change"),
            (ErrorKind::ReadOnlyFilesystem, "can only be read"),
            (ErrorKind::StorageFull, "disk is full"),
            (ErrorKind::QuotaExceeded, "disk is full"),
            (ErrorKind::CrossesDevices, "different disks"),
            (ErrorKind::Other, "the office's log says why"),
        ] {
            let error = Error::new(
                kind,
                "/tmp/home/repos/shop couldn't move: Permission denied (os error 13)",
            );

            let description = describe_move_failure(&error);

            assert!(description.contains(said), "{kind:?}: {description}");
            assert!(!description.contains('/'), "{kind:?}: {description}");
            assert!(!description.contains("os error"), "{kind:?}: {description}");
        }
    }
}
