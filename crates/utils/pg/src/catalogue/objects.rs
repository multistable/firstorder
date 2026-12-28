// SPDX-License-Identifier: Apache-2.0
//! The database's own objects but its tables: its rewrite rules, triggers, views and functions, and which of them step round a row rule.

use sqlx::PgConnection;

use super::Gap;

/// Each rewrite rule (`CREATE RULE`) of a table or a view of the database's own, in any schema but Postgres's, other than a view's own definition, by its table's name and its own: Postgres runs a rule's action with the rights of its table's owner, whom no row rule that is not forced binds.
const REWRITTEN: &str = "SELECT c.oid::regclass::text, r.rulename::text FROM pg_rewrite r
    JOIN pg_class c ON c.oid = r.ev_class JOIN pg_namespace s ON s.oid = c.relnamespace
    WHERE s.nspname NOT IN ('pg_catalog', 'information_schema')
    AND NOT (c.relkind IN ('v', 'm') AND r.rulename = '_RETURN')
    ORDER BY 1, 2";

/// Each trigger of a table or a view of the database's own, in any schema but Postgres's, other than those that Postgres makes for a foreign key, by its table's name and its own: no check reads what a trigger's function does, and Postgres runs a foreign key's cascade with the rights of the table's owner, whom no row rule that is not forced binds, and with them each trigger that fires before the cascade changes a row.
const TRIGGERS: &str = "SELECT c.oid::regclass::text, g.tgname::text FROM pg_trigger g
    JOIN pg_class c ON c.oid = g.tgrelid JOIN pg_namespace s ON s.oid = c.relnamespace
    WHERE NOT g.tgisinternal AND s.nspname NOT IN ('pg_catalog', 'information_schema')
    ORDER BY 1, 2";

/// Each view, or materialized view, of the database's own, in any schema but Postgres's, that does not run with its caller's rights, by its name as Postgres writes it, with its schema where the search path does not reach it: a view reads its tables as its owner, whom no row rule that is not forced binds, unless it is made `security_invoker`, and a materialized view keeps the rows that its owner read.
const VIEWS: &str = "SELECT c.oid::regclass::text FROM pg_class c
    JOIN pg_namespace s ON s.oid = c.relnamespace
    WHERE c.relkind IN ('v', 'm') AND s.nspname NOT IN ('pg_catalog', 'information_schema')
    AND NOT coalesce((SELECT o.option_value::boolean FROM pg_options_to_table(c.reloptions) o
        WHERE o.option_name = 'security_invoker'), false)
    ORDER BY 1";

/// Each function, or procedure, of the database's own, in any schema but Postgres's, that runs with its owner's rights (`SECURITY DEFINER`), by its name and the types that it takes.
const FUNCTIONS: &str = "SELECT f.oid::regprocedure::text FROM pg_proc f
    JOIN pg_namespace s ON s.oid = f.pronamespace
    WHERE f.prosecdef AND s.nspname NOT IN ('pg_catalog', 'information_schema')
    ORDER BY 1";

/// Reads on `connection` the gaps of the database's own objects but its tables, as [`keyed`](super::keyed) reads them: those of a rewrite rule, a trigger, a view, then a function, in that order.
pub(super) async fn gaps(connection: &mut PgConnection) -> Result<Vec<Gap>, sqlx::Error> {
    let rewritten: Vec<(String, String)> = sqlx::query_as(REWRITTEN)
        .fetch_all(&mut *connection)
        .await?;
    let triggered: Vec<(String, String)> =
        sqlx::query_as(TRIGGERS).fetch_all(&mut *connection).await?;
    let views: Vec<String> = sqlx::query_scalar(VIEWS)
        .fetch_all(&mut *connection)
        .await?;
    let functions: Vec<String> = sqlx::query_scalar(FUNCTIONS)
        .fetch_all(&mut *connection)
        .await?;
    let rewrites = rewritten
        .into_iter()
        .map(|(table, name)| Gap::Rewritten { table, name });
    let triggers = triggered
        .into_iter()
        .map(|(table, name)| Gap::Triggered { table, name });
    let views = views.into_iter().map(|view| Gap::ViewAsOwner { view });
    let functions = functions
        .into_iter()
        .map(|function| Gap::FunctionAsOwner { function });
    Ok(rewrites
        .chain(triggers)
        .chain(views)
        .chain(functions)
        .collect())
}
