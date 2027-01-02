use std::path::PathBuf;
use std::time::SystemTime;

use serde::{Deserialize, Serialize};

/// What takes one change of a migration back. Paths inside the folder that migrates are relative to it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum UndoStep {
    /// A folder whose content changes, and when it last had before.
    Touched {
        folder: PathBuf,
        modified: SystemTime,
    },
    /// The office of this database was told to pause.
    Paused {
        database: PathBuf,
    },
    /// Goes only when nothing is left in it.
    CreatedFolder {
        folder: PathBuf,
    },
    CreatedFile {
        file: PathBuf,
    },
    /// Goes with all it holds, none of which was there before.
    CreatedTree {
        folder: PathBuf,
    },
    Moved {
        from: PathBuf,
        to: PathBuf,
    },
    Changed {
        file: PathBuf,
        backup: PathBuf,
        modified: SystemTime,
    },
}
