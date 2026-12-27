// SPDX-License-Identifier: Apache-2.0
//! The roles that reach a test database: how the server comes to hold them, and what each is set to there.

use sqlx::{AssertSqlSafe, PgConnection};

use super::OWNER;
use crate::Timeouts;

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

/// Lets the migrations' database role and each of `roles` reach the test database `name`, in one transaction of the server's maintenance database, which takes [`ROLES_LOCK`] first: makes the migrations' database role, and each of `roles`, where the server holds none, sets each one's password to `word`, the server's own, or to none, gives the migrations' database role the database, and sets the two settings of each in it, and the superuser's, as `timeouts` says.
pub(super) async fn reached(
    maintenance: &mut PgConnection,
    name: &str,
    word: Option<&str>,
    timeouts: Timeouts,
    roles: &[&str],
) -> Result<(), sqlx::Error> {
    let password = word.map_or_else(|| "NULL".to_owned(), quoted);
    let mut statements = vec![
        ROLES_LOCK.to_owned(),
        MADE.to_owned(),
        format!("ALTER DATABASE {name} OWNER TO {OWNER}"),
        format!("ALTER ROLE {OWNER} PASSWORD {password}"),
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
        statements.push(format!("ALTER ROLE {named} PASSWORD {password}"));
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

/// Returns `role` as an identifier of SQL, quoted, its quotes doubled.
fn identifier(role: &str) -> String {
    format!("\"{}\"", role.replace('"', "\"\""))
}

/// Returns `text` as a literal of SQL, its quotes doubled.
fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', "''"))
}
