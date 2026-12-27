// SPDX-License-Identifier: Apache-2.0
//! What the tests of every store ask of Postgres that no store asks: every grant of a database.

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
}
