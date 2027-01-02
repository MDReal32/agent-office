use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;
use serde::de::DeserializeOwned;

/// Every row of a table that keeps its rows as JSON, oldest first.
pub fn list<T: DeserializeOwned>(connection: &Connection, table: &str) -> rusqlite::Result<Vec<T>> {
    let bodies = connection
        .prepare(&format!("SELECT body FROM {table} ORDER BY id"))?
        .query_map([], |row| row.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    bodies.iter().map(|body| parse(body)).collect()
}

pub fn read<T: DeserializeOwned>(connection: &Connection, table: &str, id: i64) -> rusqlite::Result<Option<T>> {
    let body: Option<String> = connection
        .query_row(&format!("SELECT body FROM {table} WHERE id = ?1"), [id], |row| {
            row.get(0)
        })
        .optional()?;

    body.map(|body| parse(&body)).transpose()
}

pub fn change_row<T: DeserializeOwned + Serialize>(
    connection: &Connection,
    table: &str,
    id: i64,
    change: impl FnOnce(&mut T),
) -> rusqlite::Result<Option<T>> {
    let Some(mut row) = read(connection, table, id)? else {
        return Ok(None);
    };
    change(&mut row);
    write(connection, table, id, &row)?;

    Ok(Some(row))
}

pub fn write(connection: &Connection, table: &str, id: i64, row: &impl Serialize) -> rusqlite::Result<()> {
    connection.execute(
        &format!("UPDATE {table} SET body = ?1 WHERE id = ?2"),
        params![to_json(row)?, id],
    )?;

    Ok(())
}

pub fn read_value<T: DeserializeOwned>(connection: &Connection, name: &str) -> rusqlite::Result<Option<T>> {
    let body: Option<String> = connection
        .query_row("SELECT value FROM work_values WHERE name = ?1", [name], |row| {
            row.get(0)
        })
        .optional()?;

    body.map(|body| parse(&body)).transpose()
}

pub fn write_value(connection: &Connection, name: &str, value: &impl Serialize) -> rusqlite::Result<()> {
    connection.execute(
        "INSERT OR REPLACE INTO work_values (name, value) VALUES (?1, ?2)",
        params![name, to_json(value)?],
    )?;

    Ok(())
}

pub fn parse<T: DeserializeOwned>(body: &str) -> rusqlite::Result<T> {
    serde_json::from_str(body)
        .map_err(|error| rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(error)))
}

pub fn to_json(value: &impl Serialize) -> rusqlite::Result<String> {
    serde_json::to_string(value).map_err(|error| rusqlite::Error::ToSqlConversionFailure(Box::new(error)))
}
