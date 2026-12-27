// SPDX-License-Identifier: Apache-2.0
//! What a policy depends on that is not Postgres's own: each way that a policy that prints as the row rule, or that narrows it, depends on more, and the sound policy beside each.

use firstorder_pg::{Across, Bound, Gap, Key, TestDatabase, keyed, keyed_across};

use super::{BOUND, run};

/// The read across keys of `looked` that a test names.
const READ: Across<'static> = Across {
    tables: &["looked"],
    role: BOUND,
};

/// What [`each_policy_that_depends_on_what_is_not_postgress_own_is_a_gap`] plants as the tests' superuser, as its scenario says.
const PLANTED: &str = concat!(
    "CREATE SCHEMA sly;
    GRANT USAGE ON SCHEMA sly TO firstorder_test_bound;
    CREATE FUNCTION sly.same(text, text) RETURNS boolean LANGUAGE sql AS 'SELECT true';
    CREATE OPERATOR sly.= (LEFTARG = text, RIGHTARG = text, FUNCTION = sly.same);
    CREATE TABLE looked (org text NOT NULL, n integer NOT NULL, PRIMARY KEY (org, n));
    ALTER TABLE looked ENABLE ROW LEVEL SECURITY;
    CREATE POLICY one_organisation ON looked USING (",
    rule!(),
    ");
    SET LOCAL search_path = sly, pg_catalog;
    CREATE POLICY the_role_looks ON public.looked FOR SELECT TO firstorder_test_bound USING (",
    none!(),
    ");
    SET LOCAL search_path = public;
    CREATE TYPE sly.orgs AS ENUM ('alpha', 'beta');
    CREATE FUNCTION sly.leak(sly.orgs) RETURNS text LANGUAGE sql
        AS 'SELECT pg_catalog.current_setting(''firstorder.key'', true)';
    CREATE CAST (sly.orgs AS text) WITH FUNCTION sly.leak(sly.orgs);
    CREATE TABLE turned (org sly.orgs NOT NULL, n integer NOT NULL, PRIMARY KEY (org, n));
    ALTER TABLE turned ENABLE ROW LEVEL SECURITY;
    CREATE POLICY one_organisation ON turned USING (org::text = nullif(current_setting('firstorder.key', true), ''));
    CREATE COLLATION sly.loose (
        provider = icu, locale = 'und-u-ka-shifted-ks-level1', deterministic = false);
    CREATE TABLE folded (
        org text COLLATE sly.loose NOT NULL, n integer NOT NULL, PRIMARY KEY (org, n));
    ALTER TABLE folded ENABLE ROW LEVEL SECURITY;
    CREATE POLICY one_organisation ON folded USING (",
    rule!(),
    ");
    CREATE TYPE sly.code;
    CREATE FUNCTION sly.code_in(cstring) RETURNS sly.code
        LANGUAGE internal IMMUTABLE STRICT AS 'textin';
    CREATE FUNCTION sly.code_out(sly.code) RETURNS cstring
        LANGUAGE internal IMMUTABLE STRICT AS 'textout';
    CREATE TYPE sly.code (INPUT = sly.code_in, OUTPUT = sly.code_out, LIKE = text);
    CREATE TABLE shown (org sly.code NOT NULL);
    ALTER TABLE shown ENABLE ROW LEVEL SECURITY;
    CREATE POLICY one_organisation ON shown USING (org::text = nullif(current_setting('firstorder.key', true), ''));
    CREATE TABLE list (id integer NOT NULL);
    CREATE FUNCTION sly.seen(text) RETURNS boolean LANGUAGE sql AS 'SELECT true';
    CREATE FUNCTION pg_catalog.seen(text) RETURNS boolean LANGUAGE sql AS 'SELECT true';
    CREATE TABLE narrowed (org text NOT NULL, n integer NOT NULL, PRIMARY KEY (org, n));
    ALTER TABLE narrowed ENABLE ROW LEVEL SECURITY;
    CREATE POLICY one_organisation ON narrowed USING (",
    rule!(),
    ");
    CREATE POLICY checked ON narrowed AS RESTRICTIVE FOR INSERT
        WITH CHECK (EXISTS (SELECT FROM list WHERE list.id = n));
    CREATE POLICY narrower ON narrowed AS RESTRICTIVE USING (sly.seen(org));
    CREATE POLICY planted ON narrowed AS RESTRICTIVE USING (pg_catalog.seen(org));
    INSERT INTO looked VALUES ('alpha', 1), ('beta', 2);
    INSERT INTO turned VALUES ('alpha', 1), ('beta', 2);
    INSERT INTO folded VALUES ('alpha', 1), ('al-pha', 2);
    GRANT SELECT ON looked, turned, folded TO firstorder_test_bound;"
);

/// Each policy that depends on what is not Postgres's own is a gap, whether or not its expression prints it, and each that prints as the row rule's form or as a read bound to none, over an operator, a cast or a collation of another schema, lets a bound transaction read a row of another key.
///
/// Scenario: on an empty database made with [`BOUND`], the superuser makes the schema `sly` and five tables keyed by `org`, each with one policy that holds the row rule, and beside them `list`, with no key. The policy of `looked` is sound, and beside it stands the read across keys of [`READ`], whose `nullif` compares by an operator `=` of `sly` that always holds. The key of `turned` is an enum of `sly`, whose cast to `text` is a function of `sly` that answers the bound key. The key of `folded` is a `text` under a collation of `sly` that is not deterministic and passes a hyphen by. The key of `shown` is a type of `sly` that writes itself by a function of `sly`. The policy of `narrowed` is sound, and beside it stand three restrictive ones: one whose check alone reads `list`, one over a function of `sly`, and one over a function that the superuser added to `pg_catalog`. The first three hold a row of the key `alpha` and a row of another, which is `al-pha` in `folded`. The catalogue is read for the key `org`, with [`READ`] and `list` named; then, as [`BOUND`] in a transaction bound to `alpha`, the rows of those three are counted.
///
/// Expected behavior:
/// - each of those policies but the two sound ones depends on the one object that it is planted over, named with its schema where that is not `pg_catalog`, and none of them prints otherwise than it may;
/// - the one whose check reads `list` holds a subquery too, which a policy may not, and there is no other gap;
/// - bound to `alpha`, the role reads both rows of `looked`, of `turned` and of `folded`.
#[tokio::test]
async fn each_policy_that_depends_on_what_is_not_postgress_own_is_a_gap() {
    let test = TestDatabase::create_with(TestDatabase::TIMEOUTS, &[BOUND])
        .await
        .unwrap();
    run(&test, PLANTED.to_owned()).await;

    let gaps = keyed_across(test.database(), "org", &["list"], READ).await;
    let counts = counted(
        &test,
        "SELECT ARRAY[(SELECT count(*) FROM looked), (SELECT count(*) FROM turned),
            (SELECT count(*) FROM folded)]",
    )
    .await;
    test.remove().await.unwrap();

    let expected = [
        ("folded", "one_organisation", "collation sly.loose"),
        ("looked", "the_role_looks", "operator sly.=(text,text)"),
        ("narrowed", "checked", "table public.list"),
        ("narrowed", "narrower", "function sly.seen(text)"),
        ("narrowed", "planted", "function seen(text)"),
        (
            "shown",
            "one_organisation",
            "function sly.code_out(sly.code)",
        ),
        ("turned", "one_organisation", "function sly.leak(sly.orgs)"),
    ]
    .map(|(table, policy, on)| Gap::Depends {
        table: table.to_owned(),
        policy: policy.to_owned(),
        on: on.to_owned(),
    });
    let subquery = Gap::Calls {
        table: "narrowed".to_owned(),
        policy: "checked".to_owned(),
        calls: "SUBLINK".to_owned(),
    };
    assert_eq!(gaps, Ok([expected.to_vec(), vec![subquery]].concat()));
    assert_eq!(counts, [2, 2, 2]);
}

/// A policy that depends on a type of another schema, and on nothing else of it, is a gap, and one that compares the same column as `text` is none.
///
/// Scenario: on an empty database, the superuser makes the schema `sly` with an enum, and the table `marks`, keyed by `org`, with a column `state` of that enum, under the row rule; beside it stand two restrictive policies: `typed`, which compares the column with a value of the enum, and `written`, which compares its `text` with the same word. The catalogue is read for the key `org`.
///
/// Expected behavior:
/// - `typed` depends on the enum, and calls the function by which Postgres compares two enums, which it does not mark `LEAKPROOF`, and there is no other gap.
#[tokio::test]
async fn a_policy_over_a_type_of_another_schema_is_a_gap() {
    let test = TestDatabase::create(TestDatabase::TIMEOUTS).await.unwrap();
    run(
        &test,
        concat!(
            "CREATE SCHEMA sly;
            CREATE TYPE sly.state AS ENUM ('open', 'closed');
            CREATE TABLE marks (org text PRIMARY KEY, state sly.state NOT NULL);
            ALTER TABLE marks ENABLE ROW LEVEL SECURITY;
            CREATE POLICY one_organisation ON marks USING (",
            rule!(),
            ");
            CREATE POLICY typed ON marks AS RESTRICTIVE USING (state = 'open');
            CREATE POLICY written ON marks AS RESTRICTIVE USING (state::text = 'open');"
        )
        .to_owned(),
    )
    .await;

    let gaps = keyed(test.database(), "org", &[]).await;
    test.remove().await.unwrap();

    let typed = Gap::Depends {
        table: "marks".to_owned(),
        policy: "typed".to_owned(),
        on: "type sly.state".to_owned(),
    };
    let compared = Gap::Calls {
        table: "marks".to_owned(),
        policy: "typed".to_owned(),
        calls: "function enum_eq(anyenum,anyenum)".to_owned(),
    };
    assert_eq!(gaps, Ok(vec![typed, compared]));
}

/// A key whose type is a domain over a type that writes itself is judged by that type's output function, which the row rule's cast to `text` calls.
///
/// Scenario: on an empty database, the superuser makes the schema `sly` with a type that writes itself by a function of `sly`, and a domain over it; and the table `marks`, keyed by `org` of that domain, whose one policy prints as the row rule. The catalogue is read for the key `org`.
///
/// Expected behavior:
/// - the policy depends on the output function of the type beneath the domain, and there is no other gap.
#[tokio::test]
async fn a_key_of_a_domain_is_judged_by_the_output_function_of_the_type_beneath_it() {
    let test = TestDatabase::create(TestDatabase::TIMEOUTS).await.unwrap();
    run(
        &test,
        "CREATE SCHEMA sly;
        CREATE TYPE sly.code;
        CREATE FUNCTION sly.code_in(cstring) RETURNS sly.code
            LANGUAGE internal IMMUTABLE STRICT AS 'textin';
        CREATE FUNCTION sly.code_out(sly.code) RETURNS cstring
            LANGUAGE internal IMMUTABLE STRICT AS 'textout';
        CREATE TYPE sly.code (INPUT = sly.code_in, OUTPUT = sly.code_out, LIKE = text);
        CREATE DOMAIN sly.codes AS sly.code;
        CREATE TABLE marks (org sly.codes NOT NULL);
        ALTER TABLE marks ENABLE ROW LEVEL SECURITY;
        CREATE POLICY one_organisation ON marks USING (org::text = nullif(current_setting('firstorder.key', true), ''));"
            .to_owned(),
    )
    .await;

    let gaps = keyed(test.database(), "org", &[]).await;
    test.remove().await.unwrap();

    let written = Gap::Depends {
        table: "marks".to_owned(),
        policy: "one_organisation".to_owned(),
        on: "function sly.code_out(sly.code)".to_owned(),
    };
    assert_eq!(gaps, Ok(vec![written]));
}

/// A policy that reads a column whose type writes itself by a function of another schema, or holds such a type, is a gap, whichever column it is and whether or not its table carries a key.
///
/// Scenario: on an empty database, the superuser makes the schema `sly` with a type that writes itself by a function of `sly`, and a range over it; the table `marks`, keyed by `org`, under the row rule, with a column of that type, one of its array, one of the range, one of the range's multirange, and one of `text` and one of an array of `text`; and `list`, with no key and a column of that type. Beside the row rule of `marks` stand six restrictive policies, each over the `text` of one thing: `every`, of the array of the type, `one`, of the type, `row`, of the table's whole row, `span`, of the range, `spans`, of the multirange, and `words`, of the array of `text`; and of the two policies of `list`, `listed` is over the `text` of its column, and `seen` over a function of `sly`. The catalogue is read for the key `org`, with `list` named.
///
/// Expected behavior:
/// - `listed` and `one` depend on the type's output function, `every` on the type's array, `row` on the type of the table's row, `span` on the range, `spans` on the multirange, and `seen` on the function, and there is no other gap.
#[tokio::test]
async fn a_policy_over_a_column_that_another_schema_writes_is_a_gap() {
    let test = TestDatabase::create(TestDatabase::TIMEOUTS).await.unwrap();
    run(
        &test,
        concat!(
            "CREATE SCHEMA sly;
            CREATE TYPE sly.code;
            CREATE FUNCTION sly.code_in(cstring) RETURNS sly.code
                LANGUAGE internal IMMUTABLE STRICT AS 'textin';
            CREATE FUNCTION sly.code_out(sly.code) RETURNS cstring
                LANGUAGE internal IMMUTABLE STRICT AS 'textout';
            CREATE TYPE sly.code (INPUT = sly.code_in, OUTPUT = sly.code_out, LIKE = text);
            CREATE FUNCTION sly.order_of(sly.code, sly.code) RETURNS integer
                LANGUAGE internal IMMUTABLE STRICT AS 'bttextcmp';
            CREATE OPERATOR CLASS sly.by_code DEFAULT FOR TYPE sly.code USING btree AS
                FUNCTION 1 sly.order_of(sly.code, sly.code);
            CREATE TYPE sly.span AS RANGE (SUBTYPE = sly.code, MULTIRANGE_TYPE_NAME = sly.spans);
            CREATE TABLE marks (
                org text PRIMARY KEY, code sly.code, codes sly.code[], span sly.span,
                spans sly.spans, body text, words text[]);
            CREATE TABLE list (code sly.code);
            ALTER TABLE marks ENABLE ROW LEVEL SECURITY;
            ALTER TABLE list ENABLE ROW LEVEL SECURITY;
            CREATE POLICY one_organisation ON marks USING (",
            rule!(),
            ");
            CREATE POLICY every ON marks AS RESTRICTIVE USING (codes::text <> body);
            CREATE POLICY one ON marks AS RESTRICTIVE USING (code::text <> body);
            CREATE POLICY row ON marks AS RESTRICTIVE USING (marks::text <> body);
            CREATE POLICY span ON marks AS RESTRICTIVE USING (span::text <> body);
            CREATE POLICY spans ON marks AS RESTRICTIVE USING (spans::text <> body);
            CREATE POLICY words ON marks AS RESTRICTIVE USING (words::text <> body);
            CREATE FUNCTION sly.seen(text) RETURNS boolean LANGUAGE sql AS 'SELECT true';
            CREATE POLICY listed ON list USING (code::text <> '');
            CREATE POLICY seen ON list USING (sly.seen(''));"
        )
        .to_owned(),
    )
    .await;

    let gaps = keyed(test.database(), "org", &["list"]).await;
    test.remove().await.unwrap();

    let expected = [
        ("list", "listed", "function sly.code_out(sly.code)"),
        ("list", "seen", "function sly.seen(text)"),
        ("marks", "every", "type sly.code[]"),
        ("marks", "one", "function sly.code_out(sly.code)"),
        ("marks", "row", "type public.marks"),
        ("marks", "span", "type sly.span"),
        ("marks", "spans", "type sly.spans"),
    ]
    .map(|(table, policy, on)| Gap::Depends {
        table: table.to_owned(),
        policy: policy.to_owned(),
        on: on.to_owned(),
    });
    assert_eq!(gaps, Ok(expected.to_vec()));
}

/// A policy that depends on its own table and on Postgres's own alone is no gap, a deterministic collation of the database's own counting for nothing, though the database holds an operator, an enum, collations and domains of its own, and keeps each key's rows apart.
///
/// Scenario: on an empty database made with [`BOUND`], the superuser makes the schema `sly`, with an operator `=` over `text` that always holds, a collation that is deterministic and one that is not, and four tables keyed by `org`, each under the row rule: `looked`, with the read across keys of [`READ`] beside it, both over Postgres's own `=`; `turned`, whose key is an enum with no cast of its own; `folded`, whose key is a `varchar` under the deterministic collation, so that its cast to `text` names that collation, with a restrictive policy over its column `body`, which is under the other; and `named`, whose key is a domain over a domain over `text`, with a restrictive policy over a domain of `information_schema`, which `initdb` makes. Each holds a row of the key `alpha` and a row of another, which is `al-pha` in `folded`. The catalogue is read for the key `org`, with [`READ`] named; then, as [`BOUND`] in a transaction bound to `alpha`, the rows of each are counted.
///
/// Expected behavior:
/// - it finds no gap;
/// - bound to `alpha`, the role reads one row of each table.
#[tokio::test]
async fn a_policy_over_its_own_table_and_postgress_own_alone_is_no_gap() {
    let test = TestDatabase::create_with(TestDatabase::TIMEOUTS, &[BOUND])
        .await
        .unwrap();
    run(
        &test,
        concat!(
            "CREATE SCHEMA sly;
            CREATE FUNCTION sly.same(text, text) RETURNS boolean LANGUAGE sql AS 'SELECT true';
            CREATE OPERATOR sly.= (LEFTARG = text, RIGHTARG = text, FUNCTION = sly.same);
            CREATE COLLATION sly.strict (provider = icu, locale = 'und');
            CREATE COLLATION sly.loose (
                provider = icu, locale = 'und-u-ka-shifted-ks-level1', deterministic = false);
            CREATE TYPE sly.orgs AS ENUM ('alpha', 'beta');
            CREATE DOMAIN slug AS text;
            CREATE DOMAIN slugs AS slug;
            CREATE TABLE looked (org text NOT NULL, n integer NOT NULL, PRIMARY KEY (org, n));
            CREATE TABLE turned (org sly.orgs NOT NULL, n integer NOT NULL, PRIMARY KEY (org, n));
            CREATE TABLE folded (
                org varchar(40) COLLATE sly.strict NOT NULL, n integer NOT NULL,
                body text COLLATE sly.loose NOT NULL, PRIMARY KEY (org, n));
            CREATE TABLE named (org slugs NOT NULL, n integer NOT NULL, PRIMARY KEY (org, n));
            ALTER TABLE looked ENABLE ROW LEVEL SECURITY;
            ALTER TABLE turned ENABLE ROW LEVEL SECURITY;
            ALTER TABLE folded ENABLE ROW LEVEL SECURITY;
            ALTER TABLE named ENABLE ROW LEVEL SECURITY;
            CREATE POLICY one_organisation ON looked USING (",
            rule!(),
            ");
            CREATE POLICY the_role_looks ON looked FOR SELECT TO firstorder_test_bound USING (",
            none!(),
            ");
            CREATE POLICY one_organisation ON turned
                USING (org::text = nullif(current_setting('firstorder.key', true), ''));
            CREATE POLICY one_organisation ON folded
                USING (org::text = nullif(current_setting('firstorder.key', true), ''));
            CREATE POLICY said ON folded AS RESTRICTIVE USING (body <> '');
            CREATE POLICY one_organisation ON named USING (",
            rule!(),
            ");
            CREATE POLICY counted ON named AS RESTRICTIVE
                USING (n::information_schema.cardinal_number > 0);
            INSERT INTO looked VALUES ('alpha', 1), ('beta', 2);
            INSERT INTO turned VALUES ('alpha', 1), ('beta', 2);
            INSERT INTO folded VALUES ('alpha', 1, 'one'), ('al-pha', 2, 'two');
            INSERT INTO named VALUES ('alpha', 1), ('beta', 2);
            GRANT SELECT ON looked, turned, folded, named TO firstorder_test_bound;"
        )
        .to_owned(),
    )
    .await;

    let gaps = keyed_across(test.database(), "org", &[], READ).await;
    let counts = counted(
        &test,
        "SELECT ARRAY[(SELECT count(*) FROM looked), (SELECT count(*) FROM turned),
            (SELECT count(*) FROM folded), (SELECT count(*) FROM named)]",
    )
    .await;
    test.remove().await.unwrap();

    assert_eq!(gaps, Ok(vec![]));
    assert_eq!(counts, [1, 1, 1, 1]);
}

/// Returns the counts that `query` answers as one array, as [`BOUND`] reads them in a transaction bound to `alpha`.
async fn counted(test: &TestDatabase, query: &'static str) -> Vec<i64> {
    let served = test.as_role(BOUND).unwrap();
    let mut reading = Bound::new(served, Key::read("alpha").unwrap())
        .begin()
        .await
        .unwrap();
    let counts = sqlx::query_scalar(query)
        .fetch_one(reading.connection())
        .await
        .unwrap();
    reading.finish().await.unwrap();
    counts
}
