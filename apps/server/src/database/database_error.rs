use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum DatabaseError {
    #[error("couldn't use the office's database: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("couldn't restrict the database {} to its owner: {source}", .file.display())]
    Restrict { file: PathBuf, source: std::io::Error },
}
