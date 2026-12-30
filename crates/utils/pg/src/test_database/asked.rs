// SPDX-License-Identifier: Apache-2.0
//! What the tests of every store ask of Postgres, and write into it by hand, that no store does: every grant of a database, a role as an administrator would have changed it, a history of migrations as another release would have left it, and the code of a failure.

use sqlx::AssertSqlSafe;

use super::TestDatabase;
use crate::{Database, Failure};

/// Every grant on a table or a sequence of the schema `public`, or on a table's column, to anyone but its owner, as [`TestDatabase::grants`] says them.
const GRANTS: &str = "SELECT coalesce(r.rolname::text, 'PUBLIC'), c.relname::text, a.privilege_type
    FROM pg_class c JOIN pg_namespace s ON s.oid = c.relnamespace
    CROSS JOIN LATERAL aclexplode(c.relacl) a LEFT JOIN pg_roles r ON r.oid = a.grantee
    WHERE s.nspname = 'public' AND a.grantee <> c.relowner
    UNION ALL
    SELECT coalesce(r.rolname::text, 'PUBLIC'), c.relname || '.' || t.attname, a.privilege_type
    FROM pg_attribute t JOIN pg_class c ON c.oid = t.attrelid
    JOIN pg_namespace s ON s.oid = c.relnamespace
    CROSS JOIN LATERAL aclexplode(t.attacl) a LEFT JOIN pg_roles r ON r.oid = a.grantee
    WHERE s.nspname = 'public' AND a.grantee <> c.relowner
    ORDER BY 1, 2, 3";

impl TestDatabase {
    /// Returns every grant that the catalogue of `database` holds on a table or a sequence of the schema `public`, or on a table's column, to anyone but its owner: its grantee, `PUBLIC` where it is every role; the table or the sequence, followed by `.` and the column for a column's; and the privilege, in the order of the three. So a store's test compares what its migrations granted with its own list, which says what each grant is for.
    ///
    /// # Errors
    ///
    /// The [`Failure`] of the server, where it could not be asked.
    pub async fn grants(database: &Database) -> Result<Vec<(String, String, String)>, Failure> {
        let mut reading = database.begin().await?;
        sqlx::query_as(GRANTS)
            .fetch_all(reading.connection())
            .await
            .map_err(|error| Failure::of(&error))
    }

    /// Runs `statements`, the test's own, in one transaction of the tests' superuser, and keeps it: what a test changes of a role, as a server's administrator would, which the migrations' database role may not. A role is the server's and outlives the database, so a test changes none that another test names, and drops the ones that it had made.
    ///
    /// # Errors
    ///
    /// The [`Failure`] of the server, where a statement failed or the transaction was not kept.
    pub async fn administered(&self, statements: String) -> Result<(), Failure> {
        let mut writing = self.superuser().begin().await?;
        sqlx::raw_sql(AssertSqlSafe(statements))
            .execute(writing.connection())
            .await
            .map_err(|error| Failure::of(&error))?;
        writing.finish().await
    }

    /// Keeps in the history `history` a migration one past the last that it holds, as a newer release that ran one would; what that migration would have made is the test's to make.
    ///
    /// # Errors
    ///
    /// The [`Failure`] of the server, as where the database holds no such history, or one that holds no migration.
    pub async fn keep_a_later_migration(&self, history: &str) -> Result<(), Failure> {
        self.ran(AssertSqlSafe(format!(
            "INSERT INTO {history} (version, description, success, checksum, execution_time)
            SELECT max(version) + 1, 'a later one', true, '\\x00', 0 FROM {history}"
        )))
        .await
    }

    /// Takes the migration `version` out of the history `history`, as an older release that had not run it would have left it; what the migration made stays.
    ///
    /// # Errors
    ///
    /// The [`Failure`] of the server, as where the database holds no such history.
    pub async fn take_out_the_migration(&self, history: &str, version: i64) -> Result<(), Failure> {
        self.ran(AssertSqlSafe(format!(
            "DELETE FROM {history} WHERE version = {version}"
        )))
        .await
    }

    /// Returns the code that Postgres reported with `failure`, where [`Failure::Reported`] holds one, for a test that says which failure it expects by its code; and for any other failure its case and what it holds, as its `Debug` prints them, so that a test that met another failure than its own says which.
    #[must_use]
    pub fn code(failure: &Failure) -> String {
        match failure {
            Failure::Reported {
                code: Some(code),
                words: _,
            } => code.clone(),
            Failure::Reported {
                code: None,
                words: _,
            }
            | Failure::Busy
            | Failure::Lost
            | Failure::Unique { constraint: _ }
            | Failure::OutOfOrder
            | Failure::BoundAgain
            | Failure::Unbelieved { words: _ }
            | Failure::Declined { words: _ } => format!("{failure:?}"),
        }
    }
}
