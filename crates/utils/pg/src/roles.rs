// SPDX-License-Identifier: Apache-2.0
//! The catalogue check, which reads from Postgres's catalogue whether a role that a row rule is to bind may pass it by.

use crate::{Database, Failure};

/// What lets a role pass a row rule by, as [`catalogue`] reads it from Postgres's catalogue.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Flaw {
    /// The server holds no role of the name.
    Absent {
        /// The role's name.
        role: String,
    },
    /// The role is a superuser, whom no rule binds.
    Superuser {
        /// The role's name.
        role: String,
    },
    /// The role may pass every rule by (`BYPASSRLS`).
    Bypasses {
        /// The role's name.
        role: String,
    },
    /// The role owns the table, so that a rule that is enabled and not forced does not bind it.
    Owns {
        /// The role's name.
        role: String,
        /// The table's name.
        table: String,
    },
    /// The role is a member of a role that owns a table, and so may act as that role, whom the table's rule does not bind.
    Member {
        /// The role's name.
        role: String,
        /// The name of the role that owns a table.
        of: String,
    },
}

/// Reads from the catalogue of `database` what lets each of `roles` pass a row rule by, in their order: a role that the server does not hold, a superuser, a role that may bypass every rule, one that owns a table of the database, or one that is a member, directly or through another, of a role that owns one. Which roles a rule is to bind is the caller's to say; for those, a deployment's database answers none.
///
/// A table is one of the database's own, in any schema but Postgres's.
///
/// # Errors
///
/// The [`Failure`] of the server, where the catalogue could not be read.
pub async fn catalogue(database: &Database, roles: &[&str]) -> Result<Vec<Flaw>, Failure> {
    let mut reading = database.begin().await?;
    let mut flaws = Vec::new();
    for &role in roles {
        let found: Option<(bool, bool, Vec<String>, Vec<String>)> = sqlx::query_as(
            "SELECT r.rolsuper, r.rolbypassrls,
                ARRAY(SELECT c.relname::text FROM pg_class c
                    JOIN pg_namespace s ON s.oid = c.relnamespace
                    WHERE c.relkind IN ('r', 'p') AND c.relowner = r.oid
                    AND s.nspname NOT IN ('pg_catalog', 'information_schema')
                    ORDER BY 1),
                ARRAY(SELECT DISTINCT o.rolname::text FROM pg_class c
                    JOIN pg_namespace s ON s.oid = c.relnamespace
                    JOIN pg_roles o ON o.oid = c.relowner
                    WHERE c.relkind IN ('r', 'p') AND c.relowner <> r.oid
                    AND s.nspname NOT IN ('pg_catalog', 'information_schema')
                    AND NOT r.rolsuper AND pg_has_role(r.oid, c.relowner, 'MEMBER')
                    ORDER BY 1)
            FROM pg_roles r WHERE r.rolname = $1",
        )
        .bind(role)
        .fetch_optional(reading.connection())
        .await
        .map_err(|error| Failure::of(&error))?;
        let role = role.to_owned();
        let Some((superuser, bypasses, owns, of)) = found else {
            flaws.push(Flaw::Absent { role });
            continue;
        };
        if superuser {
            flaws.push(Flaw::Superuser { role: role.clone() });
        }
        if bypasses {
            flaws.push(Flaw::Bypasses { role: role.clone() });
        }
        flaws.extend(owns.into_iter().map(|table| Flaw::Owns {
            role: role.clone(),
            table,
        }));
        flaws.extend(of.into_iter().map(|of| Flaw::Member {
            role: role.clone(),
            of,
        }));
    }
    reading.finish().await?;
    Ok(flaws)
}
