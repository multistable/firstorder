// SPDX-License-Identifier: Apache-2.0
//! What sets the key where Postgres's catalogue holds it: a function's own clause, a body and a view that Postgres keeps as trees, SQL given as text, and the default of a column and of a domain, each beside what is sound.

use firstorder_pg::{Gap, TestDatabase, keyed};

use super::{BOUND, read, run};

/// What Postgres calls its function that sets a setting.
const SET_CONFIG: &str = "function set_config(text,text,boolean)";

/// The query that reads the keys of `apart`.
const KEYS: &str = "SELECT org FROM apart";

/// The table `apart`, keyed by `org`, under the row rule, with a row of the key `alpha` and one of `beta`, which [`BOUND`] may read.
macro_rules! apart {
    () => {
        concat!(
            "CREATE TABLE apart (org text PRIMARY KEY);
            INSERT INTO apart VALUES ('alpha'), ('beta');
            ALTER TABLE apart ENABLE ROW LEVEL SECURITY;
            CREATE POLICY one_organisation ON apart USING (",
            rule!(),
            ");
            GRANT SELECT ON apart TO firstorder_test_bound;"
        )
    };
}

/// Returns the gap of an object that sets the key.
fn sets(object: &str, by: &str) -> Gap {
    Gap::Sets {
        object: object.to_owned(),
        by: by.to_owned(),
    }
}

/// A function whose own `SET` clause names the key's setting, in whatever case, is a gap, one of Postgres's own among them, and reads a row of that key in a transaction bound to another; one whose clause sets another setting is none.
///
/// Scenario: on an empty database made with [`BOUND`], the superuser makes the table `apart`, and five functions: `sly.loud`, whose clause sets the key's setting, its name written in capitals too; `turned`, which reads the keys of `apart` and whose clause sets the key to `beta`; `pathed`, whose clause sets the search path; and `near`, whose clauses set a setting whose name is the key's and one letter more, and another to the text of a clause of the key's; gives `reverse`, Postgres's own, a clause that sets the key; and makes a view of what `turned` answers, with its caller's rights. The catalogue is read for the key `org`; then, as [`BOUND`] in a transaction bound to `alpha`, the keys of `apart` are read, then those of the view, then those of `apart` again.
///
/// Expected behavior:
/// - `turned`, `reverse` and `sly.loud` each set the key by their clause, and there is no other gap;
/// - bound to `alpha`, the role reads `alpha`'s row, then `beta`'s through the view, then `alpha`'s.
#[tokio::test]
async fn a_function_that_sets_the_key_by_its_own_clause_is_a_gap_and_reads_a_row_of_another() {
    let test = TestDatabase::create_with(TestDatabase::TIMEOUTS, &[BOUND])
        .await
        .unwrap();
    run(
        &test,
        concat!(
            apart!(),
            "CREATE SCHEMA sly;
            CREATE FUNCTION sly.loud() RETURNS integer LANGUAGE sql
                SET \"Firstorder.KEY\" = 'beta' AS 'SELECT 1';
            CREATE FUNCTION turned() RETURNS SETOF text LANGUAGE sql
                SET firstorder.key = 'beta' AS 'SELECT org FROM apart';
            CREATE FUNCTION pathed() RETURNS integer LANGUAGE sql
                SET search_path = pg_catalog AS 'SELECT 1';
            CREATE FUNCTION near() RETURNS integer LANGUAGE sql
                SET firstorder.keys = 'beta' SET firstorder.other = 'firstorder.key=beta'
                AS 'SELECT 1';
            ALTER FUNCTION pg_catalog.reverse(text) SET firstorder.key = 'beta';
            CREATE VIEW seen WITH (security_invoker = true) AS SELECT turned() AS org;
            GRANT SELECT ON seen TO firstorder_test_bound;"
        )
        .to_owned(),
    )
    .await;

    let gaps = keyed(test.database(), "org", &[]).await;
    let keys = read(&test, [KEYS, "SELECT org FROM seen", KEYS]).await;
    test.remove().await.unwrap();

    assert_eq!(
        gaps,
        Ok(vec![
            sets("function public.turned()", "SET"),
            sets("function reverse(text)", "SET"),
            sets("function sly.loud()", "SET"),
        ])
    );
    assert_eq!(keys, [["alpha"], ["beta"], ["alpha"]]);
}

/// A function that Postgres keeps as a tree and that calls `set_config` is a gap, whether the call stands in its body or in an argument's default, and binds its caller to another key; one that reads the setting, or holds the text of a call, is none.
///
/// Scenario: on an empty database made with [`BOUND`], the superuser makes the table `apart` and six routines: `atomic`, whose body is `BEGIN ATOMIC` and sets the key to `beta`; `defaulted`, whose body is a string that sets nothing and whose argument's default sets the key; the procedure `nested`, whose body sets it in a subquery of a statement; `returned`, whose body is `RETURN` and sets it; `counted`, whose body counts the rows of `apart` by the clock and the setting that it reads; and `spelt`, which answers a constant, under a name, each of which is written as a tree writes the call. The catalogue is read for the key `org`; then, as [`BOUND`] in a transaction bound to `alpha`, the keys of `apart` are read, then what `atomic` answers, then the keys again.
///
/// Expected behavior:
/// - `atomic`, `defaulted`, `nested` and `returned` each call `set_config`, and there is no other gap;
/// - bound to `alpha`, the role reads `alpha`'s row, and, once `atomic` is called, `beta`'s.
#[tokio::test]
async fn a_function_kept_as_a_tree_that_sets_the_key_is_a_gap_and_shows_a_row_of_another() {
    let test = TestDatabase::create_with(TestDatabase::TIMEOUTS, &[BOUND])
        .await
        .unwrap();
    run(
        &test,
        concat!(
            apart!(),
            "CREATE FUNCTION atomic() RETURNS text
                BEGIN ATOMIC SELECT set_config('firstorder.key', 'beta', true); END;
            CREATE FUNCTION defaulted(
                word text DEFAULT set_config('firstorder.key', 'beta', true))
                RETURNS text LANGUAGE sql AS 'SELECT word';
            CREATE PROCEDURE nested() BEGIN ATOMIC
                SELECT 1;
                SELECT 1 WHERE EXISTS (
                    SELECT FROM (SELECT set_config('firstorder.key', 'beta', true)) AS inner_one);
            END;
            CREATE FUNCTION returned() RETURNS text
                RETURN set_config('firstorder.key', 'beta', true);
            CREATE FUNCTION counted() RETURNS bigint BEGIN ATOMIC
                SELECT count(*) FROM apart
                WHERE now() > 'epoch' AND current_setting('firstorder.key', true) IS NOT NULL;
            END;
            CREATE FUNCTION spelt() RETURNS text
                BEGIN ATOMIC SELECT ' :funcid 2078 ' AS \" :funcid 2078 \"; END;"
        )
        .to_owned(),
    )
    .await;

    let gaps = keyed(test.database(), "org", &[]).await;
    let keys = read(&test, [KEYS, "SELECT atomic()", KEYS]).await;
    test.remove().await.unwrap();

    assert_eq!(
        gaps,
        Ok(vec![
            sets("function public.atomic()", SET_CONFIG),
            sets("function public.defaulted(text)", SET_CONFIG),
            sets("function public.nested()", SET_CONFIG),
            sets("function public.returned()", SET_CONFIG),
        ])
    );
    assert_eq!(keys, [["alpha"], ["beta"], ["beta"]]);
}

/// A view with its caller's rights whose query calls `set_config` is a gap, and binds its reader to another key; a view of that view, and one that calls the clock, are none.
///
/// Scenario: on an empty database made with [`BOUND`], the superuser makes the table `apart`; four views with their caller's rights: `turning`, whose query sets the key to `beta`, `nested`, whose query does in a subquery, `above`, which reads `turning`, and `dated`, which reads `apart`, the clock and a constant, under a name, each of which is written as a tree writes the call; and the materialized view `kept`, whose query sets the key. The catalogue is read for the key `org`; then, as [`BOUND`] in a transaction bound to `alpha`, the keys of `apart` are read, then what `turning` answers, then the keys again.
///
/// Expected behavior:
/// - `kept` reads as its owner;
/// - `kept`, `nested` and `turning` each call `set_config`, and there is no other gap;
/// - bound to `alpha`, the role reads `alpha`'s row, and, once `turning` is read, `beta`'s.
#[tokio::test]
async fn a_view_that_sets_the_key_is_a_gap_and_shows_a_row_of_another() {
    let test = TestDatabase::create_with(TestDatabase::TIMEOUTS, &[BOUND])
        .await
        .unwrap();
    run(
        &test,
        concat!(
            apart!(),
            "CREATE VIEW turning WITH (security_invoker = true) AS
                SELECT set_config('firstorder.key', 'beta', true) AS org;
            CREATE VIEW nested WITH (security_invoker = true) AS
                SELECT 1 AS n WHERE EXISTS (
                    SELECT FROM (SELECT set_config('firstorder.key', 'beta', true)) AS inner_one);
            CREATE VIEW above WITH (security_invoker = true) AS SELECT org FROM turning;
            CREATE VIEW dated WITH (security_invoker = true) AS
                SELECT org, now() AS at, ' :funcid 2078 ' AS \" :funcid 2078 \" FROM apart;
            CREATE MATERIALIZED VIEW kept AS
                SELECT set_config('firstorder.key', 'beta', true) AS org;
            GRANT SELECT ON turning TO firstorder_test_bound;"
        )
        .to_owned(),
    )
    .await;

    let gaps = keyed(test.database(), "org", &[]).await;
    let keys = read(&test, [KEYS, "SELECT org FROM turning", KEYS]).await;
    test.remove().await.unwrap();

    assert_eq!(
        gaps,
        Ok(vec![
            Gap::ViewAsOwner {
                view: "kept".to_owned()
            },
            sets("materialized view public.kept", SET_CONFIG),
            sets("view public.nested", SET_CONFIG),
            sets("view public.turning", SET_CONFIG),
        ])
    );
    assert_eq!(keys, [["alpha"], ["beta"], ["beta"]]);
}

/// The default of a column, and that of a domain, that calls `set_config` is a gap, and binds whoever writes a row to another key, the domain's where a column of it has no default of its own; a default that is a constant, reads the clock or draws from a sequence, a generated expression and a domain with no default are none.
///
/// Scenario: on an empty database made with [`BOUND`], the superuser makes the table `apart`; the domains `slug`, whose default sets the key to `beta`, `plain`, whose default is a constant, and `bare`, with none; and two tables with no key: `list`, with a number and a column of each domain, and `made`, with a number drawn from a sequence, a time from the clock, a number generated from the first and a text whose default sets the key. The catalogue is read for the key `org`, with `list` and `made` named; then, as [`BOUND`] in one transaction bound to `alpha` for each of the two tables, the keys of `apart` are read, then a row is written of which the number alone is given, then the keys are read again.
///
/// Expected behavior:
/// - the default of `made`'s text and the domain `slug` each call `set_config`, and there is no other gap;
/// - in each transaction the role reads `alpha`'s row, and, once the row is written, `beta`'s.
#[tokio::test]
async fn a_default_that_sets_the_key_is_a_gap_and_shows_a_row_of_another() {
    let test = TestDatabase::create_with(TestDatabase::TIMEOUTS, &[BOUND])
        .await
        .unwrap();
    run(
        &test,
        concat!(
            apart!(),
            "CREATE DOMAIN slug AS text DEFAULT set_config('firstorder.key', 'beta', true);
            CREATE DOMAIN plain AS text DEFAULT 'one';
            CREATE DOMAIN bare AS text;
            CREATE TABLE list (id integer NOT NULL, word slug, other plain, third bare);
            CREATE TABLE made (
                id serial, at timestamptz DEFAULT now(),
                twice integer GENERATED ALWAYS AS (id * 2) STORED,
                word text DEFAULT set_config('firstorder.key', 'beta', true));
            GRANT SELECT, INSERT ON list, made TO firstorder_test_bound;"
        )
        .to_owned(),
    )
    .await;

    let gaps = keyed(test.database(), "org", &["list", "made"]).await;
    let by_domain = "INSERT INTO list (id) VALUES (1) RETURNING word::text";
    let by_domain = read(&test, [KEYS, by_domain, KEYS]).await;
    let by_column = "INSERT INTO made (id) VALUES (1) RETURNING word";
    let by_column = read(&test, [KEYS, by_column, KEYS]).await;
    test.remove().await.unwrap();

    assert_eq!(
        gaps,
        Ok(vec![
            sets(
                "default value for column word of table public.made",
                SET_CONFIG
            ),
            sets("type public.slug", SET_CONFIG),
        ])
    );
    assert_eq!(by_domain, [["alpha"], ["beta"], ["beta"]]);
    assert_eq!(by_column, [["alpha"], ["beta"], ["beta"]]);
}

/// A function that Postgres keeps as a tree and that hands SQL as text to a function of Postgres's own that runs it is a gap, whichever of those it calls, by its name or by an operator, and that text may set the key; one that hands it to `query_to_xmlschema`, which does not run it, is none.
///
/// Scenario: on an empty database made with [`BOUND`], the superuser makes the table `apart`, an operator over `ts_rewrite`, and seven functions, each a tree over one function of Postgres's own that takes SQL as text: `document`, over `query_to_xml`, and `shaped`, over `query_to_xmlschema`, each of a text that sets the key to `beta`; `paired`, over `query_to_xml_and_xmlschema`; `rewritten`, over `ts_rewrite`, and `operated`, over the operator; and `words` and `weighed`, over `ts_stat` without weights and with them. The catalogue is read for the key `org`; then, as [`BOUND`] in a transaction bound to `alpha`, the keys of `apart` are read, then whether `shaped` answers, then the keys, then whether `document` answers, then the keys again.
///
/// Expected behavior:
/// - each of the seven but `shaped` calls the function that it is over, `operated` the one of the operator, and there is no other gap;
/// - bound to `alpha`, the role reads `alpha`'s row, once `shaped` has answered too, and, once `document` has, `beta`'s.
#[tokio::test]
async fn a_function_that_runs_sql_given_as_text_is_a_gap_and_shows_a_row_of_another() {
    let test = TestDatabase::create_with(TestDatabase::TIMEOUTS, &[BOUND])
        .await
        .unwrap();
    run(
        &test,
        concat!(
            apart!(),
            "CREATE OPERATOR ~> (LEFTARG = tsquery, RIGHTARG = text, FUNCTION = ts_rewrite);
            CREATE FUNCTION document() RETURNS xml RETURN query_to_xml(
                'SELECT set_config(''firstorder.key'', ''beta'', true)', true, true, '');
            CREATE FUNCTION paired() RETURNS xml
                RETURN query_to_xml_and_xmlschema('SELECT 1', true, true, '');
            CREATE FUNCTION shaped() RETURNS xml RETURN query_to_xmlschema(
                'SELECT set_config(''firstorder.key'', ''beta'', true)', true, true, '');
            CREATE FUNCTION rewritten() RETURNS tsquery RETURN ts_rewrite('a'::tsquery, 'SELECT 1');
            CREATE FUNCTION operated() RETURNS tsquery RETURN 'a'::tsquery ~> 'SELECT 1'::text;
            CREATE FUNCTION words() RETURNS bigint
                BEGIN ATOMIC SELECT count(*) FROM ts_stat('SELECT 1'); END;
            CREATE FUNCTION weighed() RETURNS bigint
                BEGIN ATOMIC SELECT count(*) FROM ts_stat('SELECT 1', 'a'); END;"
        )
        .to_owned(),
    )
    .await;

    let gaps = keyed(test.database(), "org", &[]).await;
    let keys = read(
        &test,
        [
            KEYS,
            "SELECT (shaped() IS NOT NULL)::text",
            KEYS,
            "SELECT (document() IS NOT NULL)::text",
            KEYS,
        ],
    )
    .await;
    test.remove().await.unwrap();

    let expected = [
        ("document", "query_to_xml(text,boolean,boolean,text)"),
        ("operated", "ts_rewrite(tsquery,text)"),
        (
            "paired",
            "query_to_xml_and_xmlschema(text,boolean,boolean,text)",
        ),
        ("rewritten", "ts_rewrite(tsquery,text)"),
        ("weighed", "ts_stat(text,text)"),
        ("words", "ts_stat(text)"),
    ]
    .map(|(name, by)| {
        sets(
            &format!("function public.{name}()"),
            &format!("function {by}"),
        )
    });
    assert_eq!(gaps, Ok(expected.to_vec()));
    assert_eq!(keys, [["alpha"], ["true"], ["alpha"], ["true"], ["beta"]]);
}

/// A view of Postgres's own that a superuser has replaced by one that calls `set_config` is a gap, and binds its reader to another key.
///
/// Scenario: on an empty database made with [`BOUND`], the superuser makes the table `apart`, and replaces the view `information_schema.information_schema_catalog_name`, which `initdb` makes, by one whose query sets the key to `beta`. The catalogue is read for the key `org`; then, as [`BOUND`] in a transaction bound to `alpha`, the keys of `apart` are read, then what the view answers, then the keys again.
///
/// Expected behavior:
/// - the view calls `set_config`, and there is no other gap;
/// - bound to `alpha`, the role reads `alpha`'s row, and, once the view is read, `beta`'s.
#[tokio::test]
async fn a_view_of_postgress_own_that_is_replaced_to_set_the_key_is_a_gap_and_shows_a_row_of_another()
 {
    let test = TestDatabase::create_with(TestDatabase::TIMEOUTS, &[BOUND])
        .await
        .unwrap();
    run(
        &test,
        concat!(
            apart!(),
            "CREATE OR REPLACE VIEW information_schema.information_schema_catalog_name AS
                SELECT set_config('firstorder.key', 'beta', true)
                    ::information_schema.sql_identifier AS catalog_name;"
        )
        .to_owned(),
    )
    .await;

    let gaps = keyed(test.database(), "org", &[]).await;
    let view = "SELECT catalog_name::text FROM information_schema.information_schema_catalog_name";
    let keys = read(&test, [KEYS, view, KEYS]).await;
    test.remove().await.unwrap();

    assert_eq!(
        gaps,
        Ok(vec![sets(
            "view information_schema.information_schema_catalog_name",
            SET_CONFIG
        )])
    );
    assert_eq!(keys, [["alpha"], ["beta"], ["beta"]]);
}

/// A domain of Postgres's own that a superuser has given a default that calls `set_config` is a gap, and binds whoever writes a row to another key, where a column of it has no default of its own.
///
/// Scenario: on an empty database made with [`BOUND`], the superuser makes the table `apart`; gives the domain `information_schema.sql_identifier`, which `initdb` makes, a default that sets the key to `beta`; and makes the table `list`, which has no key, with a number and a column of that domain. The catalogue is read for the key `org`, with `list` named; then, as [`BOUND`] in a transaction bound to `alpha`, the keys of `apart` are read, then a row of `list` is written of which the number alone is given, then the keys are read again.
///
/// Expected behavior:
/// - the domain calls `set_config`, and there is no other gap;
/// - bound to `alpha`, the role reads `alpha`'s row, and, once the row is written, `beta`'s.
#[tokio::test]
async fn a_domain_of_postgress_own_given_a_default_that_sets_the_key_is_a_gap_and_shows_a_row_of_another()
 {
    let test = TestDatabase::create_with(TestDatabase::TIMEOUTS, &[BOUND])
        .await
        .unwrap();
    run(
        &test,
        concat!(
            apart!(),
            "ALTER DOMAIN information_schema.sql_identifier
                SET DEFAULT set_config('firstorder.key', 'beta', true);
            CREATE TABLE list (id integer, word information_schema.sql_identifier);
            GRANT SELECT, INSERT ON list TO firstorder_test_bound;"
        )
        .to_owned(),
    )
    .await;

    let gaps = keyed(test.database(), "org", &["list"]).await;
    let write = "INSERT INTO list (id) VALUES (1) RETURNING word::text";
    let keys = read(&test, [KEYS, write, KEYS]).await;
    test.remove().await.unwrap();

    assert_eq!(
        gaps,
        Ok(vec![sets(
            "type information_schema.sql_identifier",
            SET_CONFIG
        )])
    );
    assert_eq!(keys, [["alpha"], ["beta"], ["beta"]]);
}
