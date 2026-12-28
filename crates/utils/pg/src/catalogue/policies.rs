// SPDX-License-Identifier: Apache-2.0
//! The row rule of the database's own tables: whether each holds it, which policy widens it, and, with the parts that it reads, every gap of a policy and of an index's operator class.

use sqlx::PgConnection;

use super::tables::{Names, tables};
use super::{Across, Gap, calls, compared, depends};
use crate::Bound;

/// Sets, for the rest of the check's transaction, the search path under which it reads a policy's expression: Postgres's catalogue alone, with the session's temporary schema named after it, since that one is searched first where it is not named. It is a statement and calls no function, so that no name of it is looked up on the caller's path, which a function of another schema named `set_config` could otherwise take; and `SET LOCAL` ends with the transaction, whether it is finished or dropped. Postgres writes a function's name back without its schema only where the search path finds it first, so that a function of another schema that takes the name of one of Postgres's own, as a `current_setting` that a caller's search path puts first does, is then written with its schema, and never reads as Postgres's.
const CATALOGUE_ALONE: &str = "SET LOCAL search_path = pg_catalog, pg_temp";

/// Each table that has the column `$1` and whose row rule is not enabled, or has no policy for every command, permissive, whose expression is the row rule's form and whose check is that form or none, which Postgres reads as the expression, by its name of [`NAMES`](super::tables::NAMES), the oids `$3` beside the names `$4`, or as the search path writes it where those lack it.
const UNRULED: &str = tables!(
    "SELECT coalesce(n.name, t.name) FROM tables t
    LEFT JOIN unnest($3::int8[], $4::text[]) AS n (oid, name) ON n.oid = t.oid::int8
    WHERE t.key IS NOT NULL AND (NOT t.ruled OR NOT EXISTS (
        SELECT FROM pg_policy p
        WHERE p.polrelid = t.oid AND p.polpermissive AND p.polcmd = '*'
        AND pg_get_expr(p.polqual, p.polrelid) = t.rule
        AND coalesce(pg_get_expr(p.polwithcheck, p.polrelid), t.rule) = t.rule))
    ORDER BY 1"
);

/// Each permissive policy of a table that has the column `$1` whose expression or check, where it has one, is other than the row rule's form, by its table's name of [`NAMES`](super::tables::NAMES), the oids `$5` beside the names `$6`, or as the search path writes it where those lack it, and its own: Postgres lets a row through where any permissive policy does, so such a policy lets through a row of another key. But for a policy of a table that `$3` names, for `SELECT` alone, which takes no check, for the role `$4` alone, whose expression is the form of a read bound to none: the read across keys that [`Across`] names. A name of `$3` is compared with the table's of [`NAMES`](super::tables::NAMES), and a table that those lack is named by none. The exception reads as unknown only for a policy for `SELECT` with no expression, which the clause before it never reads as wider.
const WIDENED: &str = tables!(
    "SELECT coalesce(n.name, t.name), p.polname::text FROM tables t
    JOIN pg_policy p ON p.polrelid = t.oid
    LEFT JOIN unnest($5::int8[], $6::text[]) AS n (oid, name) ON n.oid = t.oid::int8
    WHERE t.key IS NOT NULL AND p.polpermissive
    AND (coalesce(pg_get_expr(p.polqual, p.polrelid), t.rule) <> t.rule
        OR coalesce(pg_get_expr(p.polwithcheck, p.polrelid), t.rule) <> t.rule)
    AND NOT (coalesce(n.name = ANY ($3::text[]), false) AND p.polcmd = 'r'
        AND p.polroles = ARRAY(SELECT r.oid FROM pg_roles r WHERE r.rolname = $4::text)
        AND pg_get_expr(p.polqual, p.polrelid) = t.none)
    ORDER BY 1, 2"
);

/// Reads on `connection` the gaps of the tables' policies, as [`keyed_across`](super::keyed_across) reads them for the key's column `column` and the read `across`: those of a row rule that is not held, then of a policy that widens it, then of what a policy depends on, then of what it calls, and then those of an operator class of an index. It reads the tables' names first, then sets [`CATALOGUE_ALONE`]'s search path, for the rest of the transaction, under which it reads each policy's expression; so it runs after every other read of the check but that of what sets the key, which asks for that path.
pub(super) async fn policy_gaps(
    connection: &mut PgConnection,
    column: &str,
    across: Across<'_>,
) -> Result<Vec<Gap>, sqlx::Error> {
    let names = Names::read(&mut *connection).await?;
    sqlx::raw_sql(CATALOGUE_ALONE)
        .execute(&mut *connection)
        .await?;
    let unruled: Vec<String> = sqlx::query_scalar(UNRULED)
        .bind(column)
        .bind(Bound::SETTING)
        .bind(&names.oids)
        .bind(&names.names)
        .fetch_all(&mut *connection)
        .await?;
    let widened: Vec<(String, String)> = sqlx::query_as(WIDENED)
        .bind(column)
        .bind(Bound::SETTING)
        .bind(across.tables)
        .bind(across.role)
        .bind(&names.oids)
        .bind(&names.names)
        .fetch_all(&mut *connection)
        .await?;
    let depends = depends::gaps(&mut *connection, column, &names).await?;
    let calls = calls::gaps(&mut *connection, column, &names).await?;
    let compared = compared::gaps(connection, column, &names).await?;
    let rules = unruled.into_iter().map(|table| Gap::Unruled { table });
    let wider = widened
        .into_iter()
        .map(|(table, policy)| Gap::Widened { table, policy });
    let policies = rules.chain(wider).chain(depends).chain(calls);
    Ok(policies.chain(compared).collect())
}
