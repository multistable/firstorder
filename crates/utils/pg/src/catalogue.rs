// SPDX-License-Identifier: Apache-2.0
//! The catalogue check, which reads from Postgres's catalogue whether a role that a row rule is to bind may pass it by, and whether the database's own tables, views, functions, rewrite rules and triggers keep each key's rows apart.

use sqlx::PgConnection;

use crate::{Bound, Database, Failure};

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

// After `tables!`, which it reads.
mod calls;
mod compared;
mod depends;
mod objects;

/// Each table that has no column `$1`, other than those that `$3` names, by its name: a name of `$3` is compared as Postgres writes the table's, so it names a table of another schema only with that schema.
const UNKEYED: &str =
    tables!("SELECT name FROM tables WHERE key IS NULL AND name <> ALL ($3::text[]) ORDER BY 1");

/// Each table of the database's own, a foreign table among them, in any schema but Postgres's, by its oid and its name as Postgres writes it, with its schema where the search path does not reach it: read before the check sets [`CATALOGUE_ALONE`]'s search path, so that the gaps of a policy name their tables as every other gap does.
const NAMES: &str = "SELECT c.oid::int8, c.oid::regclass::text FROM pg_class c
    JOIN pg_namespace s ON s.oid = c.relnamespace
    WHERE c.relkind IN ('r', 'p', 'f') AND s.nspname NOT IN ('pg_catalog', 'information_schema')";

/// Sets, for the rest of the check's transaction, the search path under which it reads a policy's expression: Postgres's catalogue alone, with the session's temporary schema named after it, since that one is searched first where it is not named. It is a statement and calls no function, so that no name of it is looked up on the caller's path, which a function of another schema named `set_config` could otherwise take; and `SET LOCAL` ends with the transaction, whether it is finished or dropped. Postgres writes a function's name back without its schema only where the search path finds it first, so that a function of another schema that takes the name of one of Postgres's own, as a `current_setting` that a caller's search path puts first does, is then written with its schema, and never reads as Postgres's.
const CATALOGUE_ALONE: &str = "SET LOCAL search_path = pg_catalog, pg_temp";

/// Each table that has the column `$1` and whose row rule is not enabled, or has no policy for every command, permissive, whose expression is the row rule's form and whose check is that form or none, which Postgres reads as the expression, by its name of [`NAMES`], the oids `$3` beside the names `$4`, or as the search path writes it where those lack it.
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

/// Each permissive policy of a table that has the column `$1` whose expression or check, where it has one, is other than the row rule's form, by its table's name of [`NAMES`], the oids `$5` beside the names `$6`, or as the search path writes it where those lack it, and its own: Postgres lets a row through where any permissive policy does, so such a policy lets through a row of another key. But for a policy of a table that `$3` names, for `SELECT` alone, which takes no check, for the role `$4` alone, whose expression is the form of a read bound to none: the read across keys that [`Across`] names. A name of `$3` is compared with the table's of [`NAMES`], and a table that those lack is named by none. The exception reads as unknown only for a policy for `SELECT` with no expression, which the clause before it never reads as wider.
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
/// A table is one of the database's own, in any schema but Postgres's. It reads no view, function, rewrite rule or trigger, though a view that runs with its owner's rights, a function that does (`SECURITY DEFINER`), a rewrite rule and a trigger that fires before a foreign key's cascade changes a row step round a rule for whoever reaches them: that is a check of a database's own objects, and no role's standing, which [`keyed`] makes.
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

/// What lets a row of one key reach a transaction of another, or of none, through the database's own tables, views, functions, rewrite rules and triggers, as [`keyed`] reads it from Postgres's catalogue. A table, a view or a function is named as Postgres writes it, with its schema where the search path does not reach it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Gap {
    /// The table has no column of the key, and its caller did not name it as one that carries none.
    Unkeyed {
        /// The table's name.
        table: String,
    },
    /// The table, or the foreign table, has the key's column, and its row rule is not enabled, or no permissive policy for every command holds the row rule's form, so that it reaches either every row or none.
    Unruled {
        /// The table's name.
        table: String,
    },
    /// A permissive policy of the table holds another expression or check than the row rule's form, and so lets through a row that the row rule would keep out; and it is no read across keys that [`Across`] names.
    Widened {
        /// The table's name.
        table: String,
        /// The policy's name.
        policy: String,
    },
    /// A policy, permissive or restrictive, of any of the database's own tables, one that carries no key among them, depends on more than a policy may. It may depend on its own table; on what is Postgres's own, which is what `initdb` made, told by an oid below 16384, and so neither an extension's object nor one that was added to `pg_catalog` later; and on a collation that is deterministic, whoever made it, since two texts are then equal only where their bytes are. All else is a gap, whether or not the policy's expression prints it: an operator, a function, a type, another table, or a collation that is not deterministic, as Postgres's catalogue records it for the policy. And so is, by the same measure, what the catalogue records for a column or its type and not for the policy: the collation of the key's column, where the policy reads it; and, for each column that the policy reads, the function by which the column's type writes itself, or the type itself where it is an array, a range or a row, the table's own among them, which Postgres writes by the functions of what it holds.
    ///
    /// The check reads nothing of what such an object does, so that a sound policy over one is a gap too: a policy over one may let through a row of another key though it prints as the row rule's form, and a restrictive policy may hand it a row of each key. Write the comparison over Postgres's own operators and types, as an enum's `text`, or write the function's expression out in the policy. Where it is the key's own column that is refused, give the column the type `text` under a deterministic collation. What another table says is kept in a column of the policy's own table, or asked by the store's statement.
    Depends {
        /// The table's name.
        table: String,
        /// The policy's name.
        policy: String,
        /// What the policy depends on, as Postgres describes it, with its schema but where that is `pg_catalog`, as `operator other.=(text,text)`.
        on: String,
    },
    /// A policy, permissive or restrictive, of any of the database's own tables, one that carries no key among them, calls more than a policy may, in its expression or its check as Postgres stores each. Of Postgres's own functions it may call those that Postgres marks `LEAKPROOF`, which it says have no side effects, whether by their names or by an operator, and `current_setting(text, boolean)`, which only reads; an object that is not Postgres's own is [`Gap::Depends`]'s. And it may hold a column, a constant, `AND`, `OR` and `NOT`, `IS NULL`, an array put together of what it may hold, and a cast of one value that calls no function, that is to a domain, or that writes the value and reads it back as `text`. All else is a gap, among it a subquery; a cast that writes a value and reads it back as any other type, as `body::integer` of a `text`; the cast of a whole array, which Postgres makes where a `varchar` is looked for in a list; and what this check cannot read.
    ///
    /// A policy that sets the key, as `set_config` of its setting does, binds its reader to another key for the rest of the transaction, whichever table it stands on, and one that runs SQL given as text, as `query_to_xml` does, runs whatever that text calls. A cast that reads a text back as a number fails on a text that is none, and its error quotes the text: Postgres may run a restrictive policy before the row rule has turned the rows of other keys away, so that the text may be another key's. The check does not tell those from a sound function that has no such mark, as `now()`, or that by which an enum's values are compared, nor from a sound cast, as one to `varchar`: those are gaps too. Compare columns, an enum's `text`, constants and the setting by operators that Postgres marks `LEAKPROOF`; look for a `varchar` in a list by its `text`, as `short::text IN ('one', 'two')`; compare a value as its own type or as its `text`, and keep what a text says of a number or a time in a column of that type; and work out anything else in the store's statement.
    Calls {
        /// The table's name.
        table: String,
        /// The policy's name.
        policy: String,
        /// What the policy calls, as Postgres describes it, as `function set_config(text,text,boolean)`; or, where that is no function, the word that Postgres stores for its kind, as `SUBLINK` for a subquery, `COERCEVIAIO` for a cast that reads a value back as another type than `text`, and `ARRAYCOERCEEXPR` for the cast of a whole array, of the first such in the policy alone.
        calls: String,
    },
    /// An index of the table, unique or not, holds the key's column, or an expression, which may be over it, by an operator class that is not Postgres's own. Postgres may find a key's rows by such an index, and then answers the rows that the class's own functions find, whatever the row rule's `=` holds of them. The check reads nothing of what a class does, so that a sound one, as an extension's, is a gap too. Hold the column by the operator class that Postgres has for its type, and keep an expression by another's out of a keyed table's indexes. An exclusion constraint that compares by equality alone is written `USING btree`, by Postgres's own classes. One that compares another column by another operator, as `EXCLUDE USING gist (org WITH =, during WITH &&)`, holds a key of `text` by an extension's class, since Postgres has none for `text` in that method, and so is a gap however it is written: keep such rows apart in the store's transaction, under a lock that it takes first.
    ComparedBy {
        /// The table's name.
        table: String,
        /// The index's name.
        name: String,
        /// The operator class, as Postgres describes it, with its schema, as `operator class other.text_ops for access method btree`.
        class: String,
    },
    /// A role other than the one that [`Across`] names, and no superuser, is a member of that role, directly or through others, whether it inherits that role's rights, may only `SET ROLE` to it, or neither: either of the first two reads every key as that role does, and the last is one grant away from it.
    Member {
        /// The member's name.
        role: String,
    },
    /// A table that [`Across`] names has a column, other than the key's, whose type, or a domain's base type, is none of Postgres's own `smallint`, `integer`, `bigint`, `uuid`, `date`, `timestamp` and `timestamptz`, and so can carry what one key holds to a read bound to none.
    Carries {
        /// The table's name.
        table: String,
        /// The column's name.
        column: String,
    },
    /// A unique index of the table, a primary key's or a unique key's among them, an exclusion constraint or a foreign key of it, does not start with the key's column; or an exclusion constraint compares that column by another operator than equality; or a foreign key references a table that has that column by another first: such a key compares values across keys, and tells one key's rows of another's.
    KeyNotFirst {
        /// The table's name.
        table: String,
        /// The index's, the exclusion constraint's or the foreign key's name.
        name: String,
    },
    /// A rewrite rule (`CREATE RULE`) of the table or the view, other than a view's own definition, runs its action with the rights of the table's owner, whom the row rule does not bind.
    Rewritten {
        /// The table's or the view's name.
        table: String,
        /// The rewrite rule's name.
        name: String,
    },
    /// A trigger of the table or the view, other than those that Postgres makes for a foreign key: the check reads no trigger's function, and one that fires before a foreign key's cascade changes a row runs with the rights of the table's owner, whom the row rule does not bind.
    Triggered {
        /// The table's or the view's name.
        table: String,
        /// The trigger's name.
        name: String,
    },
    /// The view, or the materialized view, reads its tables with its owner's rights, whom the row rule does not bind, and not with its caller's (`security_invoker`).
    ViewAsOwner {
        /// The view's name.
        view: String,
    },
    /// The function runs with its owner's rights (`SECURITY DEFINER`), whom the row rule does not bind.
    FunctionAsOwner {
        /// The function's name and the types that it takes.
        function: String,
    },
}

/// Reads from the catalogue of `database` what lets a row of one key reach a transaction of another, or of none, where each of the database's own tables, a foreign table among them, in any schema but Postgres's, keeps its key in the column `column`, but those that `outside` names, which carry no key, each as Postgres writes its name, with its schema where the search path does not reach it: a table without the column, one whose row rule is not enabled or does not hold the row rule's form, a permissive policy that widens it, a policy that depends on more than it may, a policy that calls more than it may, an index that holds the column, or an expression, by an operator class that is not Postgres's own, a unique index, an exclusion constraint or a foreign key that does not start with the column, or an exclusion constraint that compares it by another operator than equality, a rewrite rule, a trigger, a view that runs with its owner's rights, and a function that does; each in that order, and in the order of their names. The row rule's form is the column, cast to `text` where it is not of that type, equal to the setting [`Bound::SETTING`], read as none where it is missing or empty, as Postgres 17 writes a policy's expression back under a search path of its catalogue alone, which writes a function of any other schema with that schema; a policy written otherwise is read as not holding it. Postgres writes an operator inside `nullif`, and a cast, without the schema of either, so that a policy over one of another schema can print as the row rule's form: what each policy depends on is therefore read from the catalogue, and not from what it prints, and [`Gap::Depends`] says what it may depend on. Nor does Postgres record what a policy calls of its own: that is read from the expression that it stores, and [`Gap::Calls`] says what it may call. A restrictive policy is read for those two alone, and is no other gap, since it otherwise narrows what the row rule lets through.
///
/// The check does not name all that may show a transaction a row of another key. Postgres's catalogue holds each of these, and the check does not read it so far, so that each is a gap still to close:
/// - a table that `outside` names, from which a keyed table inherits (`INHERITS`): Postgres holds a read of the first to its own policies alone, and answers the second's rows with it;
/// - an expression that Postgres runs of itself, where it calls what a policy may not, as `set_config` of the key's setting: a column's default or its generated expression, a domain's default, which stands for a column that has none of its own, a table's `CHECK`, a domain's constraint, an index's expression or its predicate, and an expression that a table is partitioned by, each of which the owner of the table or of the domain can write. Postgres runs each as a row is written, or as a value is made one of the domain's;
/// - an operator class that is not Postgres's own, by which an index holds another column than the key's, or by which a table is partitioned: the class's functions run as a row is written, and as one is found;
/// - a view or a function that runs with its caller's rights and sets the key where the catalogue holds it: in the view's query, in the function's own `SET` clause, or in a body that Postgres keeps as a tree (`BEGIN ATOMIC`). A `SET` clause binds what the function reads to the other key while it runs, and either of the others may bind the rest of the transaction;
/// - an object of another schema that takes the name of one of Postgres's, where the caller's search path puts that schema first: the check reads the policies under a path of Postgres's catalogue alone, and the rest under the caller's.
///
/// And these are out of its reach:
/// - a function that runs with its caller's rights and sets the key in a body that Postgres keeps as a text of the function's own language, which the check does not judge;
/// - a setting of the key that a connection opens with, as one that the database or its role was given (`ALTER DATABASE … SET`), under which a transaction that binds itself to no key is bound to that one: the server's own file and the connection's options may give it too, so that only the connection can say it;
/// - a function of Postgres's own that a superuser has marked `LEAKPROOF`, or has replaced: the check takes Postgres's word for what is its own and for how it is marked.
///
/// The caller hands the database as its tables' owner, as a context's test of its tables does: the catalogue holds the same for every role, and the owner reaches all that the check names.
///
/// It names no read across keys: [`keyed_across`] with none.
///
/// # Errors
///
/// The [`Failure`] of the server, where the catalogue could not be read.
pub async fn keyed(
    database: &Database,
    column: &str,
    outside: &[&str],
) -> Result<Vec<Gap>, Failure> {
    let none = Across {
        tables: &[],
        role: "",
    };
    keyed_across(database, column, outside, none).await
}

/// A read across keys: the keyed tables whose rows of every key one role reads, in a transaction bound to none, each by a permissive policy for `SELECT` alone, which takes no check, for that role alone, whose expression is that none is bound, `nullif(current_setting(…, true), '') IS NULL` over the setting [`Bound::SETTING`]. A bound transaction of the role reads its key's rows alone, as every role's does, since that policy lets none through there.
#[derive(Clone, Copy, Debug)]
pub struct Across<'a> {
    /// The tables that the read takes, each as Postgres writes its name, with its schema where the search path does not reach it.
    pub tables: &'a [&'a str],
    /// The one role that the read is for, of which no other role but a superuser is a member.
    pub role: &'a str,
}

/// Reads the gaps that [`keyed`] reads, where the read `across` is no gap: a policy of a table that it names, for `SELECT` alone, for its role alone, whose expression is the form of a read bound to none, as Postgres 17 writes it back under its catalogue's search path alone, is no widening: a `current_setting` of another schema is written with that schema, and so is no such form, and an operator of another schema inside its `nullif` is what the policy depends on, a gap as [`Gap::Depends`] says. Every other policy that widens the row rule is one, the same policy for every command, for another role, for every role or on another table among them. Each role but a superuser that is a member of its role, directly or through others, is a gap of its own, as [`Gap::Member`] says. And each column of a table that it names, other than the key's, whose type is none of Postgres's own `smallint`, `integer`, `bigint`, `uuid`, `date`, `timestamp` and `timestamptz`, or a domain over one of them, is a gap of its own: such a read takes ids, numbers, dates and timestamps alone, and a type of one of those names in another schema is none of Postgres's own, whatever the search path. The gaps come in [`keyed`]'s order, those of a member after the policies', then those of a column, each in the order of their names, a column's by its table's first. A caller that names no table is read as [`keyed`] reads it.
///
/// # Errors
///
/// The [`Failure`] of the server, where the catalogue could not be read.
pub async fn keyed_across(
    database: &Database,
    column: &str,
    outside: &[&str],
    across: Across<'_>,
) -> Result<Vec<Gap>, Failure> {
    let mut reading = database.begin().await?;
    let read = |error: sqlx::Error| Failure::of(&error);
    let connection = reading.connection();
    let (unkeyed, columns) = table_gaps(&mut *connection, column, outside, across)
        .await
        .map_err(read)?;
    let objects = objects::gaps(&mut *connection).await.map_err(read)?;
    // Last: it sets the catalogue's own search path for the rest of this transaction, which
    // `finish` commits and a failure's early return drops, either of which ends the path.
    let policies = policy_gaps(connection, column, across)
        .await
        .map_err(read)?;
    reading.finish().await?;
    Ok(unkeyed
        .into_iter()
        .chain(policies)
        .chain(columns)
        .chain(objects)
        .collect())
}

/// Reads on `connection` the gaps of the tables but their policies', as [`keyed_across`] reads them for the key's column `column`, the tables `outside` and the read `across`: those of a table, then those of a member, a column and a key, in that order.
async fn table_gaps(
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
struct Names {
    /// The tables' oids.
    oids: Vec<i64>,
    /// The name of each table of `oids`, in the same place.
    names: Vec<String>,
}

impl Names {
    /// Reads the tables' names on `connection`, under the search path in force.
    async fn read(connection: &mut PgConnection) -> Result<Self, sqlx::Error> {
        let tables: Vec<(i64, String)> = sqlx::query_as(NAMES).fetch_all(connection).await?;
        let (oids, names) = tables.into_iter().unzip();
        Ok(Self { oids, names })
    }

    /// Returns the rows that `statement`, one of `tables!`, answers on `connection` for the key's column `column`, each a table's name, the name of what stands on that table, and what the check found of it: the statement reads the oids as `$3` and the names as `$4`.
    async fn found(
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

/// Reads on `connection` the gaps of the tables' policies, as [`keyed_across`] reads them for the key's column `column` and the read `across`: those of a row rule that is not held, then of a policy that widens it, then of what a policy depends on, then of what it calls, and then those of an operator class of an index. It reads the tables' names first, then sets [`CATALOGUE_ALONE`]'s search path, for the rest of the transaction, under which it reads each policy's expression; so it runs after every other read of the check.
async fn policy_gaps(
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
