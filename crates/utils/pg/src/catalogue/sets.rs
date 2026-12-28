// SPDX-License-Identifier: Apache-2.0
//! What sets the key where Postgres's catalogue holds it: a function's own `SET` clause, and a call that may set it, in what Postgres keeps as a tree.

use sqlx::PgConnection;

use super::Gap;
use crate::Bound;

/// Each object of the database that sets the setting `$1`, or may, as [`Gap::Sets`] says, as Postgres describes it, with what it sets it by: the word `SET`, or the function that it calls, each once.
///
/// - Postgres keeps a function's `SET` clause as the setting's name, `=` and the value. It finds a setting by its name in any case, and keeps the name in the case in which its session first met it, so the two names are compared in one case, by the locale `C`. Every function is read for its clause, Postgres's own among them, since a superuser can give one of those a clause.
/// - What Postgres keeps as a tree is read for what it calls: a view's query, a materialized view's among them; a function's body, where it is written as SQL and not as a string, and the defaults of its arguments, which a call runs where it leaves an argument out; a column's default, or its generated expression; and a domain's default. The text of a tree names the function of a call as `:funcid`, and an operator as `:opno`, each between two spaces and with its oid between two. It writes a space inside a name with a backslash before it, and a constant's value as numbers, so that no text of the tree reads as a call.
/// - The functions of Postgres's own that may set the key are `set_config`, and those that run SQL given as text. No mark of its catalogue tells them from the others, so they are listed. `query_to_xmlschema`, which writes the shape of a query's answer and does not run it, is none of them.
/// - 16384 is the first oid that a server gives once `initdb` has made it, and what Postgres itself made is not read for its calls.
const SETS: &str = r#"
    WITH setters (oid) AS (
        SELECT unnest(ARRAY['set_config(text,text,boolean)',
            'query_to_xml(text,boolean,boolean,text)',
            'query_to_xml_and_xmlschema(text,boolean,boolean,text)',
            'ts_rewrite(tsquery,text)', 'ts_stat(text)', 'ts_stat(text,text)'
        ]::regprocedure[]::oid[])
    ), marks (setter, mark) AS (
        SELECT s.oid, concat(' :funcid ', s.oid, ' ') FROM setters s
        UNION ALL
        SELECT s.oid, concat(' :opno ', o.oid, ' ')
        FROM setters s JOIN pg_operator o ON o.oprcode::oid = s.oid
    ), trees (class, oid, tree) AS (
        SELECT 'pg_class'::regclass, c.oid, r.ev_action::text
        FROM pg_rewrite r JOIN pg_class c ON c.oid = r.ev_class
        WHERE c.relkind IN ('v', 'm') AND r.rulename = '_RETURN'
        UNION ALL
        SELECT 'pg_proc'::regclass, f.oid, concat(f.prosqlbody::text, f.proargdefaults::text)
        FROM pg_proc f
        UNION ALL
        SELECT 'pg_attrdef'::regclass, d.oid, d.adbin::text FROM pg_attrdef d
        UNION ALL
        SELECT 'pg_type'::regclass, y.oid, y.typdefaultbin::text FROM pg_type y
    )
    SELECT pg_describe_object(t.class, t.oid, 0),
        pg_describe_object('pg_proc'::regclass, m.setter, 0)
    FROM trees t JOIN marks m ON position(m.mark IN t.tree) > 0
    WHERE t.oid >= 16384
    UNION
    SELECT pg_describe_object('pg_proc'::regclass, f.oid, 0), 'SET'
    FROM pg_proc f CROSS JOIN LATERAL unnest(f.proconfig) AS c (entry)
    WHERE lower(split_part(c.entry, '=', 1) COLLATE "C") = lower($1::text COLLATE "C")
    ORDER BY 1, 2"#;

/// Reads on `connection` each [`Gap::Sets`] of the database, in the order of the objects' descriptions and of what each sets the key by. It runs under the search path of Postgres's catalogue alone, so that an object is written with its schema but where that is `pg_catalog`, and no name of the statement is another schema's.
pub(super) async fn gaps(connection: &mut PgConnection) -> Result<Vec<Gap>, sqlx::Error> {
    let sets: Vec<(String, String)> = sqlx::query_as(SETS)
        .bind(Bound::SETTING)
        .fetch_all(connection)
        .await?;
    Ok(sets
        .into_iter()
        .map(|(object, by)| Gap::Sets { object, by })
        .collect())
}
