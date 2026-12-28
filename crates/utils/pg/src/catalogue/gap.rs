// SPDX-License-Identifier: Apache-2.0
//! What lets a row of one key reach a transaction of another, as a closed set of cases.

/// What lets a row of one key reach a transaction of another, or of none, through the database's own tables, views, functions, domains, rewrite rules and triggers, as [`keyed`](super::keyed) reads it from Postgres's catalogue. A table, a view or a function is named as Postgres writes it, with its schema where the search path does not reach it.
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
    /// A permissive policy of the table holds another expression or check than the row rule's form, and so lets through a row that the row rule would keep out; and it is no read across keys that [`Across`](super::Across) names.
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
    /// A role other than the one that [`Across`](super::Across) names, and no superuser, is a member of that role, directly or through others, whether it inherits that role's rights, may only `SET ROLE` to it, or neither: either of the first two reads every key as that role does, and the last is one grant away from it.
    Member {
        /// The member's name.
        role: String,
    },
    /// A table that [`Across`](super::Across) names has a column, other than the key's, whose type, or a domain's base type, is none of Postgres's own `smallint`, `integer`, `bigint`, `uuid`, `date`, `timestamp` and `timestamptz`, and so can carry what one key holds to a read bound to none.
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
    /// An object of the database sets the key where Postgres's catalogue holds it, or may. A function's own `SET` clause that names the key's setting binds what the function reads to another key while it runs, whoever calls it. And a call of `set_config`, or of a function of Postgres's own that runs SQL given as text, as `query_to_xml`, binds the rest of the transaction to another key, or may: in the query of a view; in the body of a function that Postgres keeps as a tree, which is one written as `BEGIN ATOMIC` or as `RETURN`, and not as a string; in the default of a function's argument; in the default of a column; or in that of a domain, which stands for a column of the domain that has no default of its own. A materialized view whose query makes such a call is named too, though it binds no reader's transaction: Postgres runs that query only as the view is made or refreshed.
    ///
    /// The check reads neither which setting such a call names nor what the text says, so that a sound call is a gap too: set another setting by the function's own `SET` clause or in the store's statement, and write out the SQL that a text holds. An object that only calls a function which sets the key is not named: that function is, where this check sees it.
    Sets {
        /// The object, as Postgres describes it, with its schema but where that is `pg_catalog`, as `function public.turned()`, `view public.seen`, `default value for column body of table public.notes`, or `type public.slug` for a domain.
        object: String,
        /// What it sets the key by: `SET` for a function's own clause, or the function that it calls, as Postgres describes it, as `function set_config(text,text,boolean)`.
        by: String,
    },
}
