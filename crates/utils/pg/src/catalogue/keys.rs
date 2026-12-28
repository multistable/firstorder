// SPDX-License-Identifier: Apache-2.0
//! The reading of every gap, in one transaction: `keyed`, with the list of what it does not see, and `keyed_across`.

use super::{Across, Gap, objects, policies::policy_gaps, sets, tables::table_gaps};
use crate::{Database, Failure};

/// Reads from the catalogue of `database` what lets a row of one key reach a transaction of another, or of none, where each of the database's own tables, a foreign table among them, in any schema but Postgres's, keeps its key in the column `column`, but those that `outside` names, which carry no key, each as Postgres writes its name, with its schema where the search path does not reach it: a table without the column, one whose row rule is not enabled or does not hold the row rule's form, a permissive policy that widens it, a policy that depends on more than it may, a policy that calls more than it may, an index that holds the column, or an expression, by an operator class that is not Postgres's own, a unique index, an exclusion constraint or a foreign key that does not start with the column, or an exclusion constraint that compares it by another operator than equality, a rewrite rule, a trigger, a view that runs with its owner's rights, a function that does, and an object that sets the key where the catalogue holds it, as [`Gap::Sets`] says; each in that order, and in the order of their names. The row rule's form is the column, cast to `text` where it is not of that type, equal to the setting [`Bound::SETTING`](crate::Bound::SETTING), read as none where it is missing or empty, as Postgres 17 writes a policy's expression back under a search path of its catalogue alone, which writes a function of any other schema with that schema; a policy written otherwise is read as not holding it. Postgres writes an operator inside `nullif`, and a cast, without the schema of either, so that a policy over one of another schema can print as the row rule's form: what each policy depends on is therefore read from the catalogue, and not from what it prints, and [`Gap::Depends`] says what it may depend on. Nor does Postgres record what a policy calls of its own: that is read from the expression that it stores, and [`Gap::Calls`] says what it may call. A restrictive policy is read for those two alone, and is no other gap, since it otherwise narrows what the row rule lets through.
///
/// The check does not name all that may show a transaction a row of another key. Postgres's catalogue holds each of these, and the check does not read it so far, so that each is a gap still to close:
/// - a table that `outside` names, from which a keyed table inherits (`INHERITS`): Postgres holds a read of the first to its own policies alone, and answers the second's rows with it;
/// - an expression that Postgres runs of itself, where it calls what a policy may not, as `set_config` of the key's setting: a table's `CHECK`, a domain's constraint, an index's expression or its predicate, and an expression that a table is partitioned by, each of which the owner of the table or of the domain can write. Postgres runs each as a row is written, or as a value is made one of the domain's, and admits in an index and in what partitions a table only a function that is marked `IMMUTABLE`, as `set_config` is not;
/// - a restrictive policy that fails on a row of another key, which Postgres may give it before the row rule has turned that row away: one that gives a column to `current_setting` as the setting's name, and `false` beside it, fails where no setting has that name, and its error quotes the column's text; and one that casts a column to a domain of Postgres's own, as `information_schema.cardinal_number`, fails where the value does not hold the domain's constraint, which tells that much of it. [`Gap::Calls`] lets a policy hold both; a domain of any other maker is [`Gap::Depends`]'s;
/// - an operator class that is not Postgres's own, by which an index holds another column than the key's, or by which a table is partitioned: the class's functions run as a row is written, and as one is found;
/// - an aggregate that is made of a function that sets the key, as `set_config`, and may bind the rest of the transaction as [`Gap::Sets`] says: Postgres keeps that function beside the aggregate, and in no tree;
/// - an object of another schema that takes the name of one of Postgres's, where the caller's search path puts that schema first: the check reads the policies, and what sets the key, under a path of Postgres's catalogue alone, and the rest under the caller's.
///
/// And these are out of its reach:
/// - a function that runs with its caller's rights and sets the key in a body that Postgres keeps as a text of the function's own language, or that is not Postgres's own and runs SQL that its caller gives it as text, as an extension's `crosstab` does, whatever holds the call: the check does not judge what such a function does;
/// - a setting of the key that a connection opens with, as one that the database or its role was given (`ALTER DATABASE … SET`), under which a transaction that binds itself to no key is bound to that one: the server's own file and the connection's options may give it too, so that only the connection can say it;
/// - a function of Postgres's own that a superuser has marked `LEAKPROOF`, or has replaced, other than by a body that sets the key and that Postgres keeps as a tree, which [`Gap::Sets`] names: the check takes Postgres's word for what is its own and for how it is marked.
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
    // After those: it sets the catalogue's own search path for the rest of this transaction,
    // under which what sets the key is read too. `finish` commits the transaction, and a
    // failure's early return drops it, either of which ends the path.
    let policies = policy_gaps(&mut *connection, column, across)
        .await
        .map_err(read)?;
    let sets = sets::gaps(connection).await.map_err(read)?;
    reading.finish().await?;
    Ok(unkeyed
        .into_iter()
        .chain(policies)
        .chain(columns)
        .chain(objects)
        .chain(sets)
        .collect())
}
