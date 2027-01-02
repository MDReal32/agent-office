use std::fs::{File, TryLockError};
use std::io::Result;
use std::time::Instant;

use super::constants::{LOCK_PATIENCE, LOCK_POLL};

/// Takes the lock of `file`, or answers `false` when someone holds it for good. A program that is just
/// being started shares its parent's open files, and with them a lock its parent has already let go of,
/// so a held lock is tried again for a moment.
pub fn take_lock(file: &File) -> Result<bool> {
    let started = Instant::now();
    loop {
        match file.try_lock() {
            Ok(()) => return Ok(true),
            Err(TryLockError::WouldBlock) if started.elapsed() < LOCK_PATIENCE => std::thread::sleep(LOCK_POLL),
            Err(TryLockError::WouldBlock) => return Ok(false),
            Err(TryLockError::Error(error)) => return Err(error),
        }
    }
}
