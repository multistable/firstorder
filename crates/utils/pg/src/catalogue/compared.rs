// SPDX-License-Identifier: Apache-2.0
//! What the indexes over the key's column compare it by: an operator class that is not Postgres's own.

use sqlx::PgConnection;

use super::Gap;
use super::tables::{Names, tables};

/// Each index of a table that has the column `$1`, unique or not, that holds that column, or an expression, which may be over it, by an operator class that is not Postgres's own, by its table's name, of the oids `$3` beside the names `$4`, or as the search path writes it where those lack it, its own, and the operator class, as Postgres describes it: each once. A column that an index only includes has no operator class, and counts for nothing. 16384 is the first oid that a server gives once `initdb` has made it.
const COMPARED: &str = tables!(
    "SELECT DISTINCT coalesce(n.name, t.name), i.relname::text,
        pg_describe_object('pg_opclass'::regclass, u.class, 0)
    FROM tables t JOIN pg_index x ON x.indrelid = t.oid JOIN pg_class i ON i.oid = x.indexrelid
    CROSS JOIN LATERAL unnest(x.indkey::int2[], x.indclass::oid[]) AS u (att, class)
    LEFT JOIN unnest($3::int8[], $4::text[]) AS n (oid, name) ON n.oid = t.oid::int8
    WHERE t.key IS NOT NULL AND u.att IN (t.key, 0) AND u.class >= 16384
    ORDER BY 1, 2, 3"
);

/// Reads on `connection` each [`Gap::ComparedBy`] of the tables that have the key's column `column`, in the order of the tables' names, the indexes' and the operator classes', each table named as `names` names it. It runs under the search path of Postgres's catalogue alone, so that an operator class is written with its schema.
pub(super) async fn gaps(
    connection: &mut PgConnection,
    column: &str,
    names: &Names,
) -> Result<Vec<Gap>, sqlx::Error> {
    let compared = names.found(connection, COMPARED, column).await?;
    Ok(compared
        .into_iter()
        .map(|(table, name, class)| Gap::ComparedBy { table, name, class })
        .collect())
}
