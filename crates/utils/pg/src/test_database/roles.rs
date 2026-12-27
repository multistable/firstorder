// SPDX-License-Identifier: Apache-2.0
//! The roles that reach a test database: how the server comes to hold them, and what each is set to there.

use std::iter;
use std::time::Duration;

use sqlx::{AssertSqlSafe, PgConnection};

use super::OWNER;
use crate::timeouts::milliseconds;
use crate::{Database, Failure, Timeouts};

/// The lock that a maker of a test database holds on the tests' server while it makes the tests' roles where they are not, and sets their password and their settings: two makers that changed one role's row at once would fail the second. Each takes it on the server's maintenance database, in the one transaction of its statements, since an advisory lock is its database's own.
const ROLES_LOCK: &str = "SELECT pg_advisory_xact_lock(hashtext('firstorder_test_roles'))";

/// Makes the migrations' database role, where the server holds none, and gives it the two rights that [`TestDatabase`](super::TestDatabase) says, once.
const MADE: &str = "DO $$ BEGIN
    IF NOT EXISTS (SELECT FROM pg_roles WHERE rolname = 'firstorder_test_owner') THEN
        CREATE ROLE firstorder_test_owner LOGIN;
        GRANT SET ON PARAMETER session_replication_role TO firstorder_test_owner;
        GRANT pg_read_all_stats TO firstorder_test_owner;
    END IF;
END $$";

/// Lets the migrations' database role and each of `roles` reach the test database `name`, in one transaction of the server's maintenance database, which takes [`ROLES_LOCK`] first: makes the migrations' database role, and each of `roles`, where the server holds none, sets each one's password to `word`, the server's own, or to none, gives the migrations' database role the database, and sets the two settings of each in it, and the superuser's, as `timeouts` says. It changes no password of `user`, the server's own user, whom `maintenance` is logged in as, though `roles` names it: a server that lets that user in with no password gives no `word`, and to set none would erase the password by which that user logs in elsewhere.
pub(super) async fn reached(
    maintenance: &mut PgConnection,
    name: &str,
    user: &str,
    word: Option<&str>,
    timeouts: Timeouts,
    roles: &[&str],
) -> Result<(), sqlx::Error> {
    let password = word.map_or_else(|| "NULL".to_owned(), quoted);
    let mut statements = vec![
        ROLES_LOCK.to_owned(),
        MADE.to_owned(),
        format!("ALTER DATABASE {name} OWNER TO {OWNER}"),
    ];
    let named: Vec<String> = roles.iter().map(|role| identifier(role)).collect();
    for (role, named) in roles.iter().zip(&named) {
        statements.push(format!(
            "DO $$ BEGIN
                IF NOT EXISTS (SELECT FROM pg_roles WHERE rolname = {literal}) THEN
                    CREATE ROLE {named} LOGIN;
                END IF;
            END $$",
            literal = quoted(role),
        ));
    }
    for role in iter::once(&OWNER)
        .chain(roles)
        .filter(|role| **role != user)
    {
        statements.push(format!(
            "ALTER ROLE {} PASSWORD {password}",
            identifier(role)
        ));
    }
    for role in [OWNER, "CURRENT_USER"]
        .into_iter()
        .chain(named.iter().map(String::as_str))
    {
        for (setting, value) in timeouts.settings() {
            statements.push(format!(
                "ALTER ROLE {role} IN DATABASE {name} SET {setting} = '{value}'"
            ));
        }
    }
    sqlx::raw_sql(AssertSqlSafe(statements.join(";\n")))
        .execute(maintenance)
        .await?;
    Ok(())
}

/// Sets how long a transaction of `role` in the test database `name` may run, as that role's own setting there, by a transaction of `superuser`. It takes no lock, since the setting is a row of that role in that database alone.
pub(super) async fn limited(
    superuser: &Database,
    name: &str,
    role: &str,
    timeout: Duration,
) -> Result<(), Failure> {
    let mut setting = superuser.begin().await?;
    sqlx::raw_sql(AssertSqlSafe(format!(
        "ALTER ROLE {} IN DATABASE {name} SET transaction_timeout = '{}'",
        identifier(role),
        milliseconds(timeout)
    )))
    .execute(setting.connection())
    .await
    .map_err(|error| Failure::of(&error))?;
    setting.finish().await
}

/// Returns `role` as an identifier of SQL, quoted, its quotes doubled.
fn identifier(role: &str) -> String {
    format!("\"{}\"", role.replace('"', "\"\""))
}

/// Returns `text` as a literal of SQL, its quotes doubled.
fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', "''"))
}
