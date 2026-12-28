// SPDX-License-Identifier: Apache-2.0
//! The tables of a database: brought to the program's by the migrations of every context that keeps some, and read for whether they are the program's, by a command that does not bring them there.

use cli::{MIGRATE, Refused};
use pg::{Address, Database, DatabaseRoles, Fit};
use serde_json::Value;

use crate::refusals::{unflowed, unkept, unmigrated, unstored};

/// Brings the tables of `database`, which `address` names, to the program's for `command`: access's migrations first, then the board's, then the flow's, bottom-up, as the contexts import one another, so that a table of the board may name one of access's. Each is told `roles`, the callers' database role and the platform's, which it grants what each may do. A database that the board's would refuse, since its log holds lines kept without a digest, is refused before any of them runs, and is left as it was.
///
/// # Errors
///
/// `usage` where the log holds lines kept without a digest; `away` where the database is not reached, and `bug` where a history does not fit its migrations or a migration fails, as where the server has no database role of a name that it is told.
pub(crate) async fn migrated(
    database: &Database,
    roles: DatabaseRoles<'_>,
    address: &Address,
    command: &str,
) -> Result<(), Box<Refused>> {
    let refused = |failure| unmigrated(failure, address, command);
    board_infrastructure::migratable(database)
        .await
        .map_err(refused)?;
    access_infrastructure::migrate(database, roles)
        .await
        .map_err(|failure| unkept(failure, address, "Access's migrations", command))?;
    board_infrastructure::migrate(database, roles)
        .await
        .map_err(refused)?;
    flow_infrastructure::migrate(database, roles)
        .await
        .map_err(|failure| unflowed(failure, address, "The flow's migrations", command))
}

/// Reads whether the tables of `database`, which `address` names, are the program's, for `command`, which works on no other and brings none there.
///
/// # Errors
///
/// `usage` where a context's migrations have not all run on it, with the first such context and those migrations, and a fix that names `migrate`; and why a history could not be read, or does not fit, as [`migrated`] refuses it.
pub(crate) async fn fitting(
    database: &Database,
    address: &Address,
    command: &str,
) -> Result<(), Box<Refused>> {
    let access = access_infrastructure::fits(database)
        .await
        .map_err(|failure| unkept(failure, address, "Access's migrations", command))?;
    let board = board_infrastructure::fits(database)
        .await
        .map_err(|failure| unstored(failure, address, "The board's migrations", command))?;
    let flow = flow_infrastructure::fits(database)
        .await
        .map_err(|failure| unflowed(failure, address, "The flow's migrations", command))?;
    for (context, fit) in [("access", access), ("board", board), ("flow", flow)] {
        match fit {
            Fit::Fits => {}
            Fit::Unkept { versions } | Fit::Behind { versions } => {
                return Err(lacking(context, &versions, address, command));
            }
        }
    }
    Ok(())
}

/// The refusal `usage`, for `command`, of a database at `address` on which the migrations `versions` of `context` have not run.
fn lacking(context: &str, versions: &[i64], address: &Address, command: &str) -> Box<Refused> {
    let numbers: Vec<String> = versions.iter().map(ToString::to_string).collect();
    Refused::usage(
        &format!(
            "The database at `{address}` is not of this program's tables: of the migrations of `{context}`, these have not run on it: {}.",
            numbers.join(", ")
        ),
        &format!(
            "Run `{}` on the database, which brings it to this program's tables, or name the database that this program serves on; then run `{command}` again.",
            MIGRATE.words
        ),
    )
    .told([
        ("database", Value::from(address.to_string())),
        ("context", Value::from(context)),
        ("migrations", Value::from(versions.to_vec())),
    ])
}

#[cfg(test)]
pub(crate) mod tests;
