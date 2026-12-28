// SPDX-License-Identifier: Apache-2.0
//! The database's own tables: how a statement of the check reads them, their names, and the gaps of a table but its policies'.

use sqlx::PgConnection;

use super::{Across, Gap};
use crate::Bound;

/// Prefixes `$then` with the statement's table `tables`: each table of the database's own, a foreign table among them, in any schema but Postgres's, by its oid and its name as Postgres writes it, with its schema where the search path in force does not reach it, with whether its row rule is enabled, the number of its column `$1`, where it has one, the row rule's form over that column, and the form of a read bound to none, each as Postgres writes a policy's expression back: the column, cast to `text` where it is not of that type, against the setting `$2`, read missing as none and empty as none; and that setting, so read, as none.
macro_rules! tables {
    ($then:literal) => {
        concat!(
            "WITH tables AS (
                SELECT c.oid, c.oid::regclass::text AS name, c.relrowsecurity AS ruled,
                    a.attnum AS key,
                    format('(%s = NULLIF(current_setting(%L::text, true), %L::text))',
                        CASE WHEN a.atttypid = 'text'::regtype THEN quote_ident(a.attname)
                            ELSE format('(%s)::text', quote_ident(a.attname)) END,
                        $2::text, '') AS rule,
                    format('(NULLIF(current_setting(%L::text, true), %L::text) IS NULL)',
                        $2::text, '') AS none
                FROM pg_class c JOIN pg_namespace s ON s.oid = c.relnamespace
                LEFT JOIN pg_attribute a
                    ON a.attrelid = c.oid AND a.attname = $1::text AND NOT a.attisdropped
                WHERE c.relkind IN ('r', 'p', 'f')
                AND s.nspname NOT IN ('pg_catalog', 'information_schema')
            ) ",
            $then
        )
    };
}
pub(super) use tables;

/// Each table that has no column `$1`, other than those that `$3` names, by its name: a name of `$3` is compared as Postgres writes the table's, so it names a table of another schema only with that schema.
const UNKEYED: &str =
    tables!("SELECT name FROM tables WHERE key IS NULL AND name <> ALL ($3::text[]) ORDER BY 1");

/// Each table of the database's own, a foreign table among them, in any schema but Postgres's, by its oid and its name as Postgres writes it, with its schema where the search path does not reach it: read before the check sets [`CATALOGUE_ALONE`](super::policies::CATALOGUE_ALONE)'s search path, so that the gaps of a policy name their tables as every other gap does.
const NAMES: &str = "SELECT c.oid::int8, c.oid::regclass::text FROM pg_class c
    JOIN pg_namespace s ON s.oid = c.relnamespace
    WHERE c.relkind IN ('r', 'p', 'f') AND s.nspname NOT IN ('pg_catalog', 'information_schema')";

/// Each column of a table that `$3` names, other than its column `$1`, whose type, or a domain's base type, is none of Postgres's own `smallint`, `integer`, `bigint`, `uuid`, `date`, `timestamp` and `timestamptz`, by its table's name and its own: a read across keys takes ids, numbers, dates and timestamps alone, and a column of another type, `text`, `jsonb` and `bytea` among them, can carry what one key holds to a transaction of none. A type is Postgres's own where its schema is `pg_catalog`, which no search path can stand in for, so that a type of one of those names in another schema, which a search path that puts its schema first resolves before Postgres's, is a gap; and a domain over a domain is one too, since its base type is the inner domain.
const CARRIES: &str = tables!(
    "SELECT t.name, a.attname::text FROM tables t
    JOIN pg_attribute a ON a.attrelid = t.oid AND a.attnum > 0 AND NOT a.attisdropped
    JOIN pg_type y ON y.oid = a.atttypid
    JOIN pg_type b ON b.oid = CASE WHEN y.typtype = 'd' THEN y.typbasetype ELSE y.oid END
    WHERE t.name = ANY ($3::text[]) AND a.attnum IS DISTINCT FROM t.key
    AND NOT (b.typnamespace = 'pg_catalog'::regnamespace AND b.typname IN (
        'int2', 'int4', 'int8', 'uuid', 'date', 'timestamp', 'timestamptz'))
    ORDER BY 1, 2"
);

/// Each role but `$1` itself, and but a superuser, whom every role counts as a member, that is a member of the role `$1`, directly or through others, by its name; none where `$2` names no table. A policy for a role lets through every role that inherits its rights, and a role that may only `SET ROLE` to it reads as it once it has, so the read across keys of `$1` is each such role's too; a member that may do neither is named as well, so that the check fails closed.
const MEMBERS: &str = "SELECT m.rolname::text FROM pg_roles r JOIN pg_roles m
        ON m.oid <> r.oid AND NOT m.rolsuper AND pg_has_role(m.oid, r.oid, 'MEMBER')
    WHERE r.rolname = $1 AND cardinality($2::text[]) > 0
    ORDER BY 1";

/// Each unique index, a primary key's and a unique key's among them, and each exclusion constraint's index, of a table that has the column `$1`, whose first column is not that column, an expression among them, or, an exclusion constraint's, whose first operator is no equality of a B-tree's; and each foreign key of such a table whose first column is not that column, or whose first column that it references, in a table that has the column, is not it; by its table's name and its own. Postgres compares each across every row, whatever a row rule lets through.
const KEY_NOT_FIRST: &str = tables!(
    "SELECT t.name, i.relname::text FROM tables t
    JOIN pg_index x ON x.indrelid = t.oid JOIN pg_class i ON i.oid = x.indexrelid
    WHERE t.key IS NOT NULL AND (x.indisunique OR x.indisexclusion)
    AND (x.indkey[0] <> t.key OR EXISTS (
        SELECT FROM pg_constraint k
        WHERE k.conindid = x.indexrelid AND k.contype = 'x' AND NOT EXISTS (
            SELECT FROM pg_amop o JOIN pg_am m ON m.oid = o.amopmethod
            WHERE o.amopopr = k.conexclop[1] AND m.amname = 'btree' AND o.amopstrategy = 3)))
    UNION ALL
    SELECT t.name, f.conname::text FROM tables t
    JOIN pg_constraint f ON f.conrelid = t.oid AND f.contype = 'f'
    LEFT JOIN tables r ON r.oid = f.confrelid
    WHERE t.key IS NOT NULL
    AND (f.conkey[1] <> t.key OR (r.key IS NOT NULL AND f.confkey[1] <> r.key))
    ORDER BY 1, 2"
);

/// Reads on `connection` the gaps of the tables but their policies', as [`keyed_across`](super::keyed_across) reads them for the key's column `column`, the tables `outside` and the read `across`: those of a table, then those of a member, a column and a key, in that order.
pub(super) async fn table_gaps(
    connection: &mut PgConnection,
    column: &str,
    outside: &[&str],
    across: Across<'_>,
) -> Result<(Vec<Gap>, Vec<Gap>), sqlx::Error> {
    let unkeyed: Vec<String> = sqlx::query_scalar(UNKEYED)
        .bind(column)
        .bind(Bound::SETTING)
        .bind(outside)
        .fetch_all(&mut *connection)
        .await?;
    let members: Vec<String> = sqlx::query_scalar(MEMBERS)
        .bind(across.role)
        .bind(across.tables)
        .fetch_all(&mut *connection)
        .await?;
    let carries: Vec<(String, String)> = sqlx::query_as(CARRIES)
        .bind(column)
        .bind(Bound::SETTING)
        .bind(across.tables)
        .fetch_all(&mut *connection)
        .await?;
    let not_first: Vec<(String, String)> = sqlx::query_as(KEY_NOT_FIRST)
        .bind(column)
        .bind(Bound::SETTING)
        .fetch_all(&mut *connection)
        .await?;
    let tables = unkeyed
        .into_iter()
        .map(|table| Gap::Unkeyed { table })
        .collect();
    let members = members.into_iter().map(|role| Gap::Member { role });
    let columns = carries
        .into_iter()
        .map(|(table, column)| Gap::Carries { table, column });
    let keys = not_first
        .into_iter()
        .map(|(table, name)| Gap::KeyNotFirst { table, name });
    Ok((tables, members.chain(columns).chain(keys).collect()))
}

/// The names of the database's own tables, as [`NAMES`] reads them.
pub(super) struct Names {
    /// The tables' oids.
    pub(super) oids: Vec<i64>,
    /// The name of each table of `oids`, in the same place.
    pub(super) names: Vec<String>,
}

impl Names {
    /// Reads the tables' names on `connection`, under the search path in force.
    pub(super) async fn read(connection: &mut PgConnection) -> Result<Self, sqlx::Error> {
        let tables: Vec<(i64, String)> = sqlx::query_as(NAMES).fetch_all(connection).await?;
        let (oids, names) = tables.into_iter().unzip();
        Ok(Self { oids, names })
    }

    /// Returns the rows that `statement`, one of `tables!`, answers on `connection` for the key's column `column`, each a table's name, the name of what stands on that table, and what the check found of it: the statement reads the oids as `$3` and the names as `$4`.
    pub(super) async fn found(
        &self,
        connection: &mut PgConnection,
        statement: &'static str,
        column: &str,
    ) -> Result<Vec<(String, String, String)>, sqlx::Error> {
        sqlx::query_as(statement)
            .bind(column)
            .bind(Bound::SETTING)
            .bind(&self.oids)
            .bind(&self.names)
            .fetch_all(connection)
            .await
    }
}
