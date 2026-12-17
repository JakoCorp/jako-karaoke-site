//! PostgreSQL dump and restore through the `pg_dump` and `psql` client tools.
//!
//! A dump is a plain SQL script of the whole database.

use std::path::Path;
use std::process::Stdio;

use percent_encoding::percent_decode_str;
use tokio::process::Command;
use url::Url;

use crate::{BackupError, Result};

const PG_DUMP: &str = "pg_dump";
const PSQL: &str = "psql";

/// Statements run before a dump is loaded, so tables the dump does not contain are removed too.
const RESET_SCHEMA: &str =
    "SET client_min_messages = warning; DROP SCHEMA public CASCADE; CREATE SCHEMA public;";

/// Options for [`dump`].
#[derive(Debug, Clone, Copy, Default)]
pub struct DumpOptions<'a> {
    /// Tables whose schema is dumped without any rows.
    pub skip_rows: &'a [&'a str],
}

/// Writes the database at `database_url` to `output` as a SQL script.
///
/// All rows are read from one consistent snapshot. Ownership and privileges are not dumped.
///
/// # Errors
///
/// Returns [`BackupError::MissingTool`] if `pg_dump` is not installed, [`BackupError::Command`]
/// if it fails, and [`BackupError::Invalid`] if `database_url` is not a valid URL.
pub async fn dump(database_url: &str, options: &DumpOptions<'_>, output: &Path) -> Result<()> {
    let mut command = connection_command(PG_DUMP, database_url)?;
    command.args(["--format=plain", "--no-owner", "--no-privileges"]);
    for table in options.skip_rows {
        command.arg(format!("--exclude-table-data={}", quote_identifier(table)));
    }
    command.arg("--file").arg(output);
    run(command, PG_DUMP).await
}

/// Replaces the `public` schema of the database at `database_url` with a dump made by [`dump`].
///
/// Everything runs in one transaction, so a failed restore leaves the database unchanged.
///
/// # Errors
///
/// Returns [`BackupError::MissingTool`] if `psql` is not installed, [`BackupError::Command`] if
/// a statement fails, and [`BackupError::Invalid`] if `database_url` is not a valid URL.
pub async fn restore(database_url: &str, input: &Path) -> Result<()> {
    let mut command = connection_command(PSQL, database_url)?;
    command
        .args([
            "--no-psqlrc",
            "--quiet",
            "--single-transaction",
            "--set=ON_ERROR_STOP=1",
        ])
        .arg("--command")
        .arg(RESET_SCHEMA)
        .arg("--file")
        .arg(input);
    run(command, PSQL).await
}

/// Builds a command for `program` that connects to the database at `database_url`.
fn connection_command(program: &str, database_url: &str) -> Result<Command> {
    let mut url = Url::parse(database_url)
        .map_err(|error| BackupError::Invalid(format!("invalid database URL: {error}")))?;
    let mut command = Command::new(program);

    if let Some(password) = url.password() {
        let password = percent_decode_str(password)
            .decode_utf8()
            .map_err(|_| BackupError::Invalid("database password is not UTF-8".to_string()))?
            .into_owned();
        url.set_password(None)
            .map_err(|()| BackupError::Invalid("invalid database URL".to_string()))?;
        command.env("PGPASSWORD", password);
    }
    command.arg("--dbname").arg(url.as_str());
    Ok(command)
}

/// Runs `command` to completion, discarding its standard output.
async fn run(mut command: Command, program: &'static str) -> Result<()> {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .kill_on_drop(true);

    let output = match command.output().await {
        Ok(output) => output,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Err(BackupError::MissingTool(program));
        }
        Err(error) => return Err(error.into()),
    };
    if output.status.success() {
        return Ok(());
    }
    Err(BackupError::Command {
        program,
        stderr: String::from_utf8_lossy(&output.stderr).trim().to_string(),
    })
}

/// Quotes a table name as a `pg_dump` pattern that matches only that exact name.
fn quote_identifier(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}
