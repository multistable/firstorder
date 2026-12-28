// SPDX-License-Identifier: Apache-2.0
//! What the policies of the database's own tables call, as the expression that Postgres stores of each holds it: a function of Postgres's own among it, which its catalogue records for no policy.

use sqlx::PgConnection;

use super::Gap;
use super::tables::{Names, tables};

/// Each policy of a table, one with the column `$1` or without it, permissive or restrictive, that calls more than [`Gap::Calls`] says that it may, by its table's name, of the oids `$3` beside the names `$4`, or as the search path writes it where those lack it, its own, and what it calls: each function of Postgres's own that it may not call, once, as Postgres describes it, and, once for each policy, the first node that it may not hold and that names no function, by the word that Postgres stores for its kind.
///
/// - Postgres stores a policy's expression, and its check, as a tree, whose text writes each node as `{`, the word of its kind, then its fields: a call names its function, `:funcid`; an operator's node its operator, `:opno`, whose function runs; and a column its type. So what a policy calls is read by its oid, which no search path and no print makes another's. The text writes a constant's value as numbers, so that no text of a policy reads as a node.
/// - A node whose kind is not listed, or whose fields stand otherwise than they are read here, is one that the policy may not hold, so that a Postgres that names a kind or a field otherwise makes a gap of a sound policy, and passes no other.
/// - A cast that writes a value and reads it back as another type is `COERCEVIAIO`, whose type stands after what it casts, as `:resulttype`, with `:resultcollid` next to it, which no other node that a policy may hold writes so. The two are counted over the policy, so that where one such cast reads its value back as another type than `text`, whose oid is 25, or names that type otherwise than it is read here, each of the policy's is one that it may not hold.
/// - A function that is not Postgres's own is left to [`Gap::Depends`], which names it. 16384 is the first oid that a server gives once `initdb` has made it.
const CALLS: &str = tables!(
    "SELECT coalesce(n.name, t.name), p.polname::text, c.calls
    FROM tables t JOIN pg_policy p ON p.polrelid = t.oid
    CROSS JOIN LATERAL concat(p.polqual::text, p.polwithcheck::text) AS e (tree)
    CROSS JOIN LATERAL (
        SELECT DISTINCT ON (f.oid)
            coalesce(pg_describe_object('pg_proc'::regclass, f.oid, 0), m.found[1]) AS calls
        FROM regexp_matches(e.tree,
            '[{]([^ }]*)( :varno [0-9]+ :varattno -?[0-9]+ :vartype ([0-9]+)| :funcid ([0-9]+)| :opno ([0-9]+))?',
            'g') WITH ORDINALITY AS m (found, place)
        LEFT JOIN pg_operator o ON o.oid = m.found[5]::oid
        LEFT JOIN pg_proc f ON f.oid = coalesce(m.found[4]::oid, o.oprcode::oid)
        WHERE CASE
            WHEN f.oid IS NOT NULL THEN f.oid < 16384 AND NOT f.proleakproof
                AND f.oid <> 'current_setting(text,boolean)'::regprocedure
            WHEN m.found[3] IS NOT NULL THEN false
            WHEN m.found[1] = 'COERCEVIAIO' THEN regexp_count(e.tree, '[{]COERCEVIAIO ')
                <> regexp_count(e.tree, ' :resulttype 25 :resultcollid ')
            ELSE m.found[1] <> ALL (ARRAY['ARRAYEXPR', 'BOOLEXPR', 'COERCETODOMAIN',
                'CONST', 'NULLTEST', 'RELABELTYPE']) END
        ORDER BY f.oid, m.place
    ) AS c
    LEFT JOIN unnest($3::int8[], $4::text[]) AS n (oid, name) ON n.oid = t.oid::int8
    ORDER BY 1, 2, 3"
);

/// Reads on `connection` each [`Gap::Calls`] of the tables' policies, for the key's column `column`, in the order of the tables' names, the policies' and what they call, each table named as `names` names it. It runs under the search path of Postgres's catalogue alone, so that a function of Postgres's own is written without a schema.
pub(super) async fn gaps(
    connection: &mut PgConnection,
    column: &str,
    names: &Names,
) -> Result<Vec<Gap>, sqlx::Error> {
    let found = names.found(connection, CALLS, column).await?;
    Ok(found
        .into_iter()
        .map(|(table, policy, calls)| Gap::Calls {
            table,
            policy,
            calls,
        })
        .collect())
}
