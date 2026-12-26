use std::time::Duration;

use crate::messages::constants::MAX_IMAGE_DATA_LENGTH;

/// The largest picture taken, which is a little larger once it is written as base64.
pub const PICTURE_SIZE: usize = MAX_IMAGE_DATA_LENGTH / 4 * 3;

/// How many files Discord takes with one message, and how large they may be together, below the 25
/// mebibytes a request may have.
pub const SENT_PICTURES: usize = 10;
pub const SENT_SIZE: usize = 20 * 1024 * 1024;

/// How long a message with files may take to reach Discord.
pub const UPLOAD_TIMEOUT: Duration = Duration::from_mins(3);
