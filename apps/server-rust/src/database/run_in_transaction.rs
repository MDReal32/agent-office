use rusqlite::Connection;

/// Runs `change` in one transaction, rolled back when it fails.
pub fn run_in_transaction<Result, Error>(
    connection: &mut Connection,
    change: impl FnOnce(&rusqlite::Transaction) -> std::result::Result<Result, Error>,
) -> std::result::Result<Result, Error>
where
    Error: From<rusqlite::Error>,
{
    let transaction = connection.transaction()?;
    let result = change(&transaction)?;
    transaction.commit()?;

    Ok(result)
}
