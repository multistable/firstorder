// SPDX-License-Identifier: Apache-2.0
//! What the policies of the keyed tables depend on that is not Postgres's own, as its catalogue records it and not as an expression prints.

use sqlx::PgConnection;

use super::Gap;
use crate::Bound;

/// Each policy of a table that has the column `$1`, permissive or restrictive, that depends on what is not Postgres's own, by its table's name, of the oids `$3` beside the names `$4`, or as the search path writes it where those lack it, its own, and what it depends on, as Postgres describes it: each object once.
///
/// - Postgres records in `pg_depend` each function, operator, type, collation and table that a policy's expression or check names, whether or not the expression prints it, and leaves out those that no server can drop. Of what is recorded, the policy's own table and its columns count for nothing.
/// - A policy that reads the column `$1` compares it by that column's collation, and may cast it to `text` by its type's output function. Postgres records the first for the column and the second for the type, and neither for the policy, so both count here as the policy's. A domain's output function is that of the type beneath it.
/// - A collation counts only where it is not deterministic, since two keys may then be equal: under any other, two texts are equal where their bytes are.
/// - What is Postgres's own has an oid below 16384, the first that a server gives once `initdb` has made it. So a function that was later added to the schema `pg_catalog` is none of Postgres's own.
const DEPENDS: &str = tables!(
    "SELECT DISTINCT coalesce(n.name, t.name), p.polname::text,
        pg_describe_object(o.class, o.oid, 0)
    FROM tables t JOIN pg_policy p ON p.polrelid = t.oid
    JOIN pg_depend d ON d.classid = 'pg_policy'::regclass AND d.objid = p.oid
    LEFT JOIN pg_attribute a ON d.refclassid = 'pg_class'::regclass AND d.refobjid = t.oid
        AND a.attrelid = t.oid AND a.attnum = d.refobjsubid AND a.attnum = t.key
    LEFT JOIN pg_type y ON y.oid = a.atttypid
    LEFT JOIN pg_collation l ON l.oid = CASE
        WHEN d.refclassid = 'pg_collation'::regclass THEN d.refobjid ELSE a.attcollation END
    CROSS JOIN LATERAL (VALUES
        (d.refclassid, d.refobjid, d.refclassid <> 'pg_collation'::regclass
            AND NOT (d.refclassid = 'pg_class'::regclass AND d.refobjid = t.oid)),
        ('pg_proc'::regclass::oid, y.typoutput::oid, true),
        ('pg_collation'::regclass::oid, l.oid, NOT l.collisdeterministic)
    ) AS o (class, oid, counts)
    LEFT JOIN unnest($3::int8[], $4::text[]) AS n (oid, name) ON n.oid = t.oid::int8
    WHERE t.key IS NOT NULL AND o.counts AND o.oid >= 16384
    ORDER BY 1, 2, 3"
);

/// Reads on `connection` each [`Gap::Depends`] of the tables that have the key's column `column`, in the order of the tables' names, the policies' and what they depend on, each table named by the one of `names` that stands beside its oid in `oids`. It runs under the search path of Postgres's catalogue alone, so that what a policy depends on is written with its schema.
pub(super) async fn gaps(
    connection: &mut PgConnection,
    column: &str,
    oids: &[i64],
    names: &[String],
) -> Result<Vec<Gap>, sqlx::Error> {
    let depends: Vec<(String, String, String)> = sqlx::query_as(DEPENDS)
        .bind(column)
        .bind(Bound::SETTING)
        .bind(oids)
        .bind(names)
        .fetch_all(connection)
        .await?;
    Ok(depends
        .into_iter()
        .map(|(table, policy, on)| Gap::Depends { table, policy, on })
        .collect())
}
