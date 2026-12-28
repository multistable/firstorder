// SPDX-License-Identifier: Apache-2.0
//! What the policies of the database's own tables depend on that is not Postgres's own, as its catalogue records it and not as an expression prints.

use sqlx::PgConnection;

use super::Gap;
use super::tables::{Names, tables};

/// Each policy of a table, one with the column `$1` or without it, permissive or restrictive, that depends on more than [`Gap::Depends`] says that it may, by its table's name, of the oids `$3` beside the names `$4`, or as the search path writes it where those lack it, its own, and what it depends on, as Postgres describes it: each object once.
///
/// - Postgres records in `pg_depend` each function, operator, type, collation and table that a policy's expression or check names, whether or not the expression prints it, and leaves out those that no server can drop. Of what is recorded, the policy's own table and its columns count for nothing.
/// - A policy that reads the column `$1` compares it by that column's collation, which Postgres records for the column, and for the policy too only where its expression names it, as a `varchar`'s cast to `text` does; so it is read here from the column.
/// - A policy may cast each column that it reads, or its table's whole row, to `text`, by the output function of its type, which Postgres records for the type alone; so the types are read here from the policy's stored expression, which writes each column that it reads as `{VAR`, with its type's oid. A domain's output function is that of the type beneath it. Postgres writes an array, a row, a range and a multirange by a function of its own that calls those of what they hold, so that such a type is named itself, where it is not Postgres's own.
/// - 16384 is the first oid that a server gives once `initdb` has made it.
const DEPENDS: &str = tables!(
    "SELECT coalesce(n.name, t.name), p.polname::text,
        pg_describe_object(o.class, o.oid, 0)
    FROM tables t JOIN pg_policy p ON p.polrelid = t.oid
    JOIN pg_depend d ON d.classid = 'pg_policy'::regclass AND d.objid = p.oid
    LEFT JOIN pg_attribute a ON d.refclassid = 'pg_class'::regclass AND d.refobjid = t.oid
        AND a.attrelid = t.oid AND a.attnum = d.refobjsubid AND a.attnum = t.key
    LEFT JOIN pg_collation l ON l.oid = CASE
        WHEN d.refclassid = 'pg_collation'::regclass THEN d.refobjid ELSE a.attcollation END
    CROSS JOIN LATERAL (VALUES
        (d.refclassid, d.refobjid, d.refclassid <> 'pg_collation'::regclass
            AND NOT (d.refclassid = 'pg_class'::regclass AND d.refobjid = t.oid)),
        ('pg_collation'::regclass::oid, l.oid, NOT l.collisdeterministic)
    ) AS o (class, oid, counts)
    LEFT JOIN unnest($3::int8[], $4::text[]) AS n (oid, name) ON n.oid = t.oid::int8
    WHERE o.counts AND o.oid >= 16384
    UNION
    SELECT coalesce(n.name, t.name), p.polname::text, pg_describe_object(o.class, o.oid, 0)
    FROM tables t JOIN pg_policy p ON p.polrelid = t.oid
    CROSS JOIN LATERAL regexp_matches(concat(p.polqual::text, p.polwithcheck::text),
        '[{]VAR :varno [0-9]+ :varattno -?[0-9]+ :vartype ([0-9]+)', 'g') AS m (found)
    JOIN pg_type y ON y.oid = m.found[1]::oid
    CROSS JOIN LATERAL (VALUES
        ('pg_proc'::regclass::oid, y.typoutput::oid),
        ('pg_type'::regclass::oid, CASE WHEN y.typoutput IN ('array_out'::regproc,
            'record_out'::regproc, 'range_out'::regproc, 'multirange_out'::regproc)
            THEN y.oid END)
    ) AS o (class, oid)
    LEFT JOIN unnest($3::int8[], $4::text[]) AS n (oid, name) ON n.oid = t.oid::int8
    WHERE o.oid >= 16384
    ORDER BY 1, 2, 3"
);

/// Reads on `connection` each [`Gap::Depends`] of the tables' policies, for the key's column `column`, in the order of the tables' names, the policies' and what they depend on, each table named as `names` names it. It runs under the search path of Postgres's catalogue alone, so that what a policy depends on is written with its schema but where that is `pg_catalog`.
pub(super) async fn gaps(
    connection: &mut PgConnection,
    column: &str,
    names: &Names,
) -> Result<Vec<Gap>, sqlx::Error> {
    let depends = names.found(connection, DEPENDS, column).await?;
    Ok(depends
        .into_iter()
        .map(|(table, policy, on)| Gap::Depends { table, policy, on })
        .collect())
}
