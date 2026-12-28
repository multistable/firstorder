// SPDX-License-Identifier: Apache-2.0
//! What lets a role that a row rule is to bind pass it by: the role's own standing, and that of each role that it is a member of.

use crate::{Database, Failure};

/// Each role whose standing lets the role `$1` pass a row rule by, as Postgres's catalogue reads it: the role itself first, then, unless it is a superuser, whom every role counts as a member, each role that it is a member of, directly or through others, in the order of their names. Each comes with whether it is the role itself, whether it is a superuser, whether it may bypass every rule, and the tables of the database that it owns, in any schema but Postgres's.
const STANDING: &str = "SELECT o.rolname::text, o.oid = r.oid, o.rolsuper, o.rolbypassrls,
    ARRAY(SELECT c.relname::text FROM pg_class c
        JOIN pg_namespace s ON s.oid = c.relnamespace
        WHERE c.relkind IN ('r', 'p') AND c.relowner = o.oid
        AND s.nspname NOT IN ('pg_catalog', 'information_schema')
        ORDER BY 1)
    FROM pg_roles r JOIN pg_roles o
        ON o.oid = r.oid OR (NOT r.rolsuper AND pg_has_role(r.oid, o.oid, 'MEMBER'))
    WHERE r.rolname = $1
    ORDER BY o.oid <> r.oid, 1";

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
    /// The role is a member, directly or through others, of a role that is a superuser, may bypass every rule or owns a table, and so may act as that role, by `SET ROLE` or by the rights that it inherits, and pass the rule by as that role would.
    Member {
        /// The role's name.
        role: String,
        /// The flaw of the role that it is a member of: a superuser, a role that bypasses, or one that owns a table, each of which names that role.
        of: Box<Self>,
    },
}

/// Reads from the catalogue of `database` what lets each of `roles` pass a row rule by, in their order: a role that the server does not hold, a superuser, a role that may bypass every rule, one that owns a table of the database, or one that is a member, directly or through others, of a role that is any of these, which is read as that role is. Which roles a rule is to bind is the caller's to say; for those, a deployment's database answers none.
///
/// A table is one of the database's own, in any schema but Postgres's. It reads no view, function, rewrite rule or trigger, though a view that runs with its owner's rights, a function that does (`SECURITY DEFINER`), a rewrite rule and a trigger that fires before a foreign key's cascade changes a row step round a rule for whoever reaches them: that is a check of a database's own objects, and no role's standing, which [`keyed`](super::keyed) makes.
///
/// # Errors
///
/// The [`Failure`] of the server, where the catalogue could not be read.
pub async fn catalogue(database: &Database, roles: &[&str]) -> Result<Vec<Flaw>, Failure> {
    let mut reading = database.begin().await?;
    let mut flaws = Vec::new();
    for &role in roles {
        let standing: Vec<(String, bool, bool, bool, Vec<String>)> = sqlx::query_as(STANDING)
            .bind(role)
            .fetch_all(reading.connection())
            .await
            .map_err(|error| Failure::of(&error))?;
        if standing.is_empty() {
            flaws.push(Flaw::Absent {
                role: role.to_owned(),
            });
        }
        for (name, itself, superuser, bypasses, owns) in standing {
            let found = own(&name, (superuser, bypasses), owns);
            if itself {
                flaws.extend(found);
            } else {
                flaws.extend(found.into_iter().map(|of| Flaw::Member {
                    role: role.to_owned(),
                    of: Box::new(of),
                }));
            }
        }
    }
    reading.finish().await?;
    Ok(flaws)
}

/// Returns the flaws of the role `role` by its own standing alone: a superuser where the first of `rights` holds, one that bypasses where the second does, and the owner of each table of `owns`.
fn own(role: &str, rights: (bool, bool), owns: Vec<String>) -> Vec<Flaw> {
    let (superuser, bypasses) = rights;
    let mut flaws = Vec::new();
    if superuser {
        flaws.push(Flaw::Superuser {
            role: role.to_owned(),
        });
    }
    if bypasses {
        flaws.push(Flaw::Bypasses {
            role: role.to_owned(),
        });
    }
    flaws.extend(owns.into_iter().map(|table| Flaw::Owns {
        role: role.to_owned(),
        table,
    }));
    flaws
}
