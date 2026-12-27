// SPDX-License-Identifier: Apache-2.0
//! What a policy calls: one that binds its reader to another key, each way that a policy calls more than it may, the sound policies beside them, and what Postgres's own mark on a function says.

use firstorder_pg::{Bound, Gap, Key, TestDatabase, keyed};

use super::{BOUND, run};

/// Returns the gap of a policy that calls what it may not.
fn calls(table: &str, policy: &str, calls: &str) -> Gap {
    Gap::Calls {
        table: table.to_owned(),
        policy: policy.to_owned(),
        calls: calls.to_owned(),
    }
}

/// A policy that sets the key binds its reader to another key, and is a gap in its expression and in its check, on a table with a key and on one with none.
///
/// Scenario: on an empty database made with [`BOUND`], the superuser makes four tables: `apart` and `turned`, keyed by `org`, each with a row of the key `alpha` and one of `beta`, and `written`, keyed too, each under the row rule; and `list`, with no key and one row. Beside the row rule of `turned` stands a restrictive policy that sets the key to `beta`, for the transaction alone; beside that of `written`, one for inserts whose check alone does; and the one policy of `list` does. The catalogue is read for the key `org`, with `list` named. Then, as [`BOUND`], the keys of `apart` are read in a transaction bound to `alpha`, and again in it once `list` is read; and those of `turned` twice in another.
///
/// Expected behavior:
/// - each of the three policies calls `set_config`, and there is no other gap;
/// - bound to `alpha`, the role reads `alpha`'s row of `apart`, and, once `list` is read, `beta`'s in its place;
/// - bound to `alpha`, its second read of `turned` is `beta`'s row.
#[tokio::test]
async fn a_policy_that_sets_the_key_is_a_gap_and_shows_a_row_of_another() {
    let test = TestDatabase::create_with(TestDatabase::TIMEOUTS, &[BOUND])
        .await
        .unwrap();
    run(
        &test,
        concat!(
            "CREATE TABLE apart (org text PRIMARY KEY);
            CREATE TABLE turned (org text PRIMARY KEY);
            CREATE TABLE written (org text PRIMARY KEY);
            CREATE TABLE list (id integer NOT NULL);
            INSERT INTO apart VALUES ('alpha'), ('beta');
            INSERT INTO turned VALUES ('alpha'), ('beta');
            INSERT INTO list VALUES (1);
            ALTER TABLE apart ENABLE ROW LEVEL SECURITY;
            ALTER TABLE turned ENABLE ROW LEVEL SECURITY;
            ALTER TABLE written ENABLE ROW LEVEL SECURITY;
            ALTER TABLE list ENABLE ROW LEVEL SECURITY;
            CREATE POLICY one_organisation ON apart USING (",
            rule!(),
            ");
            CREATE POLICY one_organisation ON turned USING (",
            rule!(),
            ");
            CREATE POLICY one_organisation ON written USING (",
            rule!(),
            ");
            CREATE POLICY turning ON turned AS RESTRICTIVE
                USING (set_config('firstorder.key', 'beta', true) = 'beta');
            CREATE POLICY checked ON written AS RESTRICTIVE FOR INSERT
                WITH CHECK (set_config('firstorder.key', 'beta', true) = 'beta');
            CREATE POLICY listed ON list
                USING (set_config('firstorder.key', 'beta', true) = 'beta');
            GRANT SELECT ON apart, turned, list TO firstorder_test_bound;"
        )
        .to_owned(),
    )
    .await;

    let gaps = keyed(test.database(), "org", &["list"]).await;
    let apart = read(
        &test,
        [
            "SELECT org FROM apart",
            "SELECT id::text FROM list",
            "SELECT org FROM apart",
        ],
    )
    .await;
    let turned = read(&test, ["SELECT org FROM turned"; 2]).await;
    test.remove().await.unwrap();

    let sets = "function set_config(text,text,boolean)";
    assert_eq!(
        gaps,
        Ok(vec![
            calls("list", "listed", sets),
            calls("turned", "turning", sets),
            calls("written", "checked", sets),
        ])
    );
    assert_eq!(apart, [["alpha"], ["1"], ["beta"]]);
    assert_eq!(turned[1], ["beta"]);
}

/// A restrictive policy that reads a text back as a number is a gap, and its error shows a bound transaction the text of another key's row.
///
/// Scenario: on an empty database made with [`BOUND`], the superuser makes the table `marks`, keyed by `org`, under the row rule, with a row of the key `alpha` whose text is a number, and one of `beta` whose text is words; and beside the row rule a restrictive policy that asks that the text, read as an integer, is above 0. The catalogue is read for the key `org`; then, as [`BOUND`] in a transaction bound to `alpha`, the keys of `marks` are read.
///
/// Expected behavior:
/// - the policy calls the cast, by the word that Postgres stores for it, and there is no other gap;
/// - the read fails, and Postgres's message quotes the words of `beta`'s row.
#[tokio::test]
async fn a_policy_that_reads_a_text_as_a_number_is_a_gap_and_shows_a_text_of_another() {
    let test = TestDatabase::create_with(TestDatabase::TIMEOUTS, &[BOUND])
        .await
        .unwrap();
    run(
        &test,
        concat!(
            "CREATE TABLE marks (org text NOT NULL, body text NOT NULL);
            INSERT INTO marks VALUES ('alpha', '1'), ('beta', 'the words of beta');
            ALTER TABLE marks ENABLE ROW LEVEL SECURITY;
            CREATE POLICY one_organisation ON marks USING (",
            rule!(),
            ");
            CREATE POLICY numbered ON marks AS RESTRICTIVE USING (body::integer > 0);
            GRANT SELECT ON marks TO firstorder_test_bound;"
        )
        .to_owned(),
    )
    .await;

    let gaps = keyed(test.database(), "org", &[]).await;
    let served = test.as_role(BOUND).unwrap();
    let mut reading = Bound::new(served, Key::read("alpha").unwrap())
        .begin()
        .await
        .unwrap();
    let refused = sqlx::query_scalar::<_, String>("SELECT org FROM marks")
        .fetch_all(reading.connection())
        .await
        .unwrap_err();
    drop(reading);
    test.remove().await.unwrap();

    assert_eq!(gaps, Ok(vec![calls("marks", "numbered", "COERCEVIAIO")]));
    assert_eq!(
        refused.as_database_error().unwrap().message(),
        "invalid input syntax for type integer: \"the words of beta\""
    );
}

/// A policy that calls a function of Postgres's own that Postgres does not mark `LEAKPROOF`, by its name or by an operator, or that holds a node that a policy may not, is a gap, named by the function or by the node.
///
/// Scenario: on an empty database, the superuser makes the table `marks`, keyed by `org`, under the row rule, and beside it nine restrictive policies, each over one thing: SQL given as text (`query_to_xml`), a table read by its name (`table_to_xml`), a value written as JSON (`to_jsonb`), two arrays compared, the clock (`now`), a subquery that reads no table, the database role that reads (`current_user`), a `varchar` found in a list, and a number written as `text` and read back as a number. The catalogue is read for the key `org`.
///
/// Expected behavior:
/// - each of the nine policies calls the one thing that it is planted over: the first five the function, the operator's own for the arrays, and the last four the node, which is the cast of the whole list for the `varchar`, and there is no other gap.
#[tokio::test]
async fn a_policy_that_calls_what_postgres_does_not_mark_is_a_gap() {
    let test = TestDatabase::create(TestDatabase::TIMEOUTS).await.unwrap();
    run(
        &test,
        concat!(
            "CREATE TABLE marks (
                org text PRIMARY KEY, n integer, body text, words text[], at timestamptz,
                short varchar(9));
            ALTER TABLE marks ENABLE ROW LEVEL SECURITY;
            CREATE POLICY one_organisation ON marks USING (",
            rule!(),
            ");
            CREATE POLICY arrays ON marks AS RESTRICTIVE USING (words = ARRAY['one']);
            CREATE POLICY clock ON marks AS RESTRICTIVE USING (at < now());
            CREATE POLICY document ON marks AS RESTRICTIVE USING (to_jsonb(body) IS NOT NULL);
            CREATE POLICY query ON marks AS RESTRICTIVE
                USING (query_to_xml('SELECT 1', true, true, '') IS NOT NULL);
            CREATE POLICY reader ON marks AS RESTRICTIVE USING (body = current_user::text);
            CREATE POLICY reread ON marks AS RESTRICTIVE USING (n::text::integer > 0);
            CREATE POLICY short ON marks AS RESTRICTIVE USING (short IN ('one', 'two'));
            CREATE POLICY subquery ON marks AS RESTRICTIVE USING ((SELECT n > 0));
            CREATE POLICY whole ON marks AS RESTRICTIVE
                USING (table_to_xml('marks', true, true, '') IS NOT NULL);"
        )
        .to_owned(),
    )
    .await;

    let gaps = keyed(test.database(), "org", &[]).await;
    test.remove().await.unwrap();

    let expected = [
        ("arrays", "function array_eq(anyarray,anyarray)"),
        ("clock", "function now()"),
        ("document", "function to_jsonb(anyelement)"),
        ("query", "function query_to_xml(text,boolean,boolean,text)"),
        ("reader", "SQLVALUEFUNCTION"),
        ("reread", "COERCEVIAIO"),
        ("short", "ARRAYCOERCEEXPR"),
        ("subquery", "SUBLINK"),
        (
            "whole",
            "function table_to_xml(regclass,boolean,boolean,text)",
        ),
    ]
    .map(|(policy, called)| calls("marks", policy, called));
    assert_eq!(gaps, Ok(expected.to_vec()));
}

/// A policy that compares columns, constants and the setting by operators that Postgres marks `LEAKPROOF` is no gap, whichever of the nodes that a policy may hold it is made of.
///
/// Scenario: on an empty database, the superuser makes the schema `sly` with an enum, and the table `marks`, keyed by `org`, under the row rule, and beside it seven restrictive policies: one that joins comparisons of numbers by `AND`, `OR` and `NOT`; one that finds a text in a list; one that finds the `text` of a `varchar` in one; one that asks whether a column is null; one that compares an enum's `text`; one that compares a number cast to a domain of `information_schema`, which `initdb` makes; and one that compares a text with a constant that is written as a call is stored. The catalogue is read for the key `org`.
///
/// Expected behavior:
/// - it finds no gap.
#[tokio::test]
async fn a_policy_that_compares_by_what_postgres_marks_is_no_gap() {
    let test = TestDatabase::create(TestDatabase::TIMEOUTS).await.unwrap();
    run(
        &test,
        concat!(
            "CREATE SCHEMA sly;
            CREATE TYPE sly.state AS ENUM ('open', 'closed');
            CREATE TABLE marks (
                org text PRIMARY KEY, n integer, large bigint, body text, short varchar(9),
                state sly.state);
            ALTER TABLE marks ENABLE ROW LEVEL SECURITY;
            CREATE POLICY one_organisation ON marks USING (",
            rule!(),
            ");
            CREATE POLICY joined ON marks AS RESTRICTIVE
                USING ((n > 0 AND large = n) OR NOT large <= 9);
            CREATE POLICY listed ON marks AS RESTRICTIVE USING (body IN ('one', 'two'));
            CREATE POLICY missing ON marks AS RESTRICTIVE USING (body IS NULL);
            CREATE POLICY named ON marks AS RESTRICTIVE USING (state::text = 'open');
            CREATE POLICY ranged ON marks AS RESTRICTIVE
                USING (n::information_schema.cardinal_number > 0);
            CREATE POLICY short ON marks AS RESTRICTIVE USING (short::text IN ('one', 'two'));
            CREATE POLICY stored ON marks AS RESTRICTIVE USING (body <> '{FUNCEXPR :funcid 2078');"
        )
        .to_owned(),
    )
    .await;

    let gaps = keyed(test.database(), "org", &[]).await;
    test.remove().await.unwrap();

    assert_eq!(gaps, Ok(vec![]));
}

/// Of Postgres's own functions that it marks `LEAKPROOF`, which a policy may call, one alone is volatile, as a function that writes a setting is, and it draws an id; and none takes or answers a value of any type, and so runs that type's functions.
///
/// Scenario: on an empty database, the catalogue is read for each function of an oid that `initdb` gives, marked `LEAKPROOF`, that is volatile, or that takes or answers a pseudo-type; and for the marks of `int4eq`, `set_config` and `texteq`.
///
/// Expected behavior:
/// - `gen_random_uuid` is the one such function;
/// - `int4eq` and `texteq` are marked, and `set_config` is not.
#[tokio::test]
async fn what_postgres_marks_leakproof_writes_no_setting() {
    let test = TestDatabase::create(TestDatabase::TIMEOUTS).await.unwrap();

    let mut reading = test.superuser().begin().await.unwrap();
    let volatile_or_of_any: Vec<String> = sqlx::query_scalar(
        "SELECT f.oid::regprocedure::text FROM pg_proc f
        WHERE f.proleakproof AND f.oid < 16384 AND (f.provolatile = 'v' OR EXISTS (
            SELECT FROM pg_type y WHERE y.typtype = 'p'
            AND y.oid = ANY (f.prorettype || f.proargtypes::oid[])))
        ORDER BY 1",
    )
    .fetch_all(reading.connection())
    .await
    .unwrap();
    let marks: Vec<bool> = sqlx::query_scalar(
        "SELECT f.proleakproof FROM pg_proc f WHERE f.proname IN ('int4eq', 'set_config', 'texteq')
        ORDER BY f.proname",
    )
    .fetch_all(reading.connection())
    .await
    .unwrap();
    drop(reading);
    test.remove().await.unwrap();

    assert_eq!(volatile_or_of_any, ["gen_random_uuid()"]);
    assert_eq!(marks, [true, false, true]);
}

/// Returns what each of `queries` answers, in their order, as [`BOUND`] reads them in one transaction bound to `alpha`.
async fn read<const N: usize>(test: &TestDatabase, queries: [&'static str; N]) -> Vec<Vec<String>> {
    let served = test.as_role(BOUND).unwrap();
    let mut reading = Bound::new(served, Key::read("alpha").unwrap())
        .begin()
        .await
        .unwrap();
    let mut answers = Vec::new();
    for query in queries {
        let answer = sqlx::query_scalar(query)
            .fetch_all(reading.connection())
            .await
            .unwrap();
        answers.push(answer);
    }
    reading.finish().await.unwrap();
    answers
}
