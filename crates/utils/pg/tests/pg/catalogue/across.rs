// SPDX-License-Identifier: Apache-2.0
//! A read across keys that a caller names: the one policy that it lets through, what that policy lets a role read, and each wider policy and each column that it names.

use firstorder_pg::{Across, Bound, Database, Gap, Key, TestDatabase, keyed, keyed_across};

use super::BOUND;

/// A second role that the tests name, for whom no read is named.
const OTHER: &str = "firstorder_test_other";

/// The form of a read bound to none, over the setting of a bound transaction, as a context's migration writes it.
macro_rules! none {
    () => {
        "nullif(current_setting('firstorder.key', true), '') IS NULL"
    };
}

/// What [`a_named_read_across_keys_is_no_gap_and_reads_every_key_bound_to_none_alone`] plants as the migrations' role: the table `looked`, whose key `org` is first in its primary key, with a number, a `uuid`, a time, a date and a domain over a number, under the row rule, and a policy by which [`BOUND`] alone reads every row for `SELECT` alone where none is bound; two rows of the keys `alpha` and `beta`; and the grant of every row to [`BOUND`].
const LOOKED: &str = concat!(
    "CREATE DOMAIN tally AS bigint;
    CREATE TABLE looked (
        org text NOT NULL PRIMARY KEY, seq bigint NOT NULL, card uuid, due timestamptz,
        day date, n tally);
    ALTER TABLE looked ENABLE ROW LEVEL SECURITY;
    CREATE POLICY one_organisation ON looked USING (",
    rule!(),
    ") WITH CHECK (",
    rule!(),
    ");
    CREATE POLICY the_role_looks ON looked FOR SELECT TO firstorder_test_bound USING (",
    none!(),
    ");
    INSERT INTO looked (org, seq) VALUES ('alpha', 1), ('beta', 2);
    GRANT SELECT ON looked TO firstorder_test_bound;"
);

/// A read across keys that is named is no gap, and lets its role read every key's rows in a transaction bound to none, and its own key's alone in a bound one; read with no read named, the same policy widens the row rule.
///
/// Scenario: on an empty database made with [`BOUND`], the migrations' role plants [`LOOKED`]. The catalogue is read for the key `org` with the read of `looked` for [`BOUND`] named, and again with none named; Postgres's writing of the policy's expression is read; then, as [`BOUND`], `looked`'s keys are read in a transaction bound to none, and in one bound to `alpha`.
///
/// Expected behavior:
/// - with the read named, it finds no gap; with none, the policy widens the rule;
/// - Postgres writes the expression back as the check reads it;
/// - bound to none the role reads both keys, and bound to `alpha` that key's alone.
#[tokio::test]
async fn a_named_read_across_keys_is_no_gap_and_reads_every_key_bound_to_none_alone() {
    let test = TestDatabase::create_with(TestDatabase::TIMEOUTS, &[BOUND])
        .await
        .unwrap();
    test.kept(LOOKED).await.unwrap();
    let read = Across {
        tables: &["looked"],
        role: BOUND,
    };

    let named = keyed_across(test.database(), "org", &[], read).await;
    let unnamed = keyed(test.database(), "org", &[]).await;
    let written = written(&test, "the_role_looks").await;
    let served = test.as_role(BOUND).unwrap();
    let unbound = keys(&served, None).await;
    let alpha = keys(&served, Some(Key::read("alpha").unwrap())).await;
    test.remove().await.unwrap();

    assert_eq!(named, Ok(vec![]));
    assert_eq!(
        unnamed,
        Ok(vec![Gap::Widened {
            table: "looked".to_owned(),
            policy: "the_role_looks".to_owned()
        }])
    );
    assert_eq!(
        written,
        "(NULLIF(current_setting('firstorder.key'::text, true), ''::text) IS NULL)"
    );
    assert_eq!(unbound, ["alpha", "beta"]);
    assert_eq!(alpha, ["alpha"]);
}

/// What [`each_wider_read_across_keys_and_each_column_that_carries_more_is_a_gap`] plants as the migrations' role, as its scenario says.
const WIDER: &str = concat!(
    "CREATE DOMAIN word AS text;
    CREATE TABLE looked (
        org text NOT NULL PRIMARY KEY, seq bigint NOT NULL, body text, doc jsonb, blob bytea,
        said word);
    ALTER TABLE looked ENABLE ROW LEVEL SECURITY;
    CREATE POLICY one_organisation ON looked USING (",
    rule!(),
    ");
    CREATE POLICY every_command ON looked TO firstorder_test_bound USING (",
    none!(),
    ");
    CREATE POLICY another_role ON looked FOR SELECT TO firstorder_test_other USING (",
    none!(),
    ");
    CREATE POLICY every_role ON looked FOR SELECT USING (",
    none!(),
    ");
    CREATE POLICY two_roles ON looked FOR SELECT
        TO firstorder_test_bound, firstorder_test_other USING (",
    none!(),
    ");
    CREATE POLICY another_setting ON looked FOR SELECT TO firstorder_test_bound
        USING (nullif(current_setting('firstorder.other', true), '') IS NULL);
    CREATE POLICY everything ON looked FOR SELECT TO firstorder_test_bound USING (true);
    CREATE TABLE unnamed (org text NOT NULL PRIMARY KEY, seq bigint NOT NULL);
    ALTER TABLE unnamed ENABLE ROW LEVEL SECURITY;
    CREATE POLICY one_organisation ON unnamed USING (",
    rule!(),
    ");
    CREATE POLICY the_role_looks ON unnamed FOR SELECT TO firstorder_test_bound USING (",
    none!(),
    ");"
);

/// Each policy wider than a named read across keys is a gap: for every command, for another role, for every role, for that role and another, over another setting, letting every row through, or on a table that is not named; and on a named table each column, other than the key, of `text`, `jsonb`, `bytea` or a domain over `text` is a gap.
///
/// Scenario: on an empty database made with [`BOUND`] and [`OTHER`], the migrations' role makes a domain over `text` and the table `looked`, keyed first in its primary key, with a number, a `text`, a `jsonb`, a `bytea` and a column of the domain, under the row rule, with six policies: one for every command for [`BOUND`] where none is bound, one for `SELECT` for [`OTHER`] so, one for every role so, one for both roles so, one for [`BOUND`] where none is bound in another setting, and one for [`BOUND`] that lets every row through; and the table `unnamed`, keyed, under the row rule, with the one policy that a named read holds. The catalogue is read for the key `org` with the read of `looked` alone for [`BOUND`] named.
///
/// Expected behavior:
/// - each of `looked`'s six policies widens the rule, and so does `unnamed`'s;
/// - `looked`'s columns of `text`, `jsonb`, `bytea` and the domain carry more than a number, and its number carries nothing.
#[tokio::test]
async fn each_wider_read_across_keys_and_each_column_that_carries_more_is_a_gap() {
    let test = TestDatabase::create_with(TestDatabase::TIMEOUTS, &[BOUND, OTHER])
        .await
        .unwrap();
    test.kept(WIDER).await.unwrap();
    let read = Across {
        tables: &["looked"],
        role: BOUND,
    };

    let gaps = keyed_across(test.database(), "org", &[], read).await;
    test.remove().await.unwrap();

    let widened = |table: &str, policy: &str| Gap::Widened {
        table: table.to_owned(),
        policy: policy.to_owned(),
    };
    let carries = |column: &str| Gap::Carries {
        table: "looked".to_owned(),
        column: column.to_owned(),
    };
    assert_eq!(
        gaps,
        Ok(vec![
            widened("looked", "another_role"),
            widened("looked", "another_setting"),
            widened("looked", "every_command"),
            widened("looked", "every_role"),
            widened("looked", "everything"),
            widened("looked", "two_roles"),
            widened("unnamed", "the_role_looks"),
            carries("blob"),
            carries("body"),
            carries("doc"),
            carries("said"),
        ])
    );
}

/// Returns the expression of `looked`'s policy `policy`, as Postgres writes it back.
async fn written(test: &TestDatabase, policy: &str) -> String {
    let mut reading = test.database().begin().await.unwrap();
    let written = sqlx::query_scalar(
        "SELECT pg_get_expr(polqual, polrelid) FROM pg_policy
        WHERE polrelid = 'looked'::regclass AND polname = $1",
    )
    .bind(policy)
    .fetch_one(reading.connection())
    .await
    .unwrap();
    reading.finish().await.unwrap();
    written
}

/// Returns the keys of `looked`'s rows, in order, as a transaction of `served` reads them, bound to `key` where one is given, and to none where none is.
async fn keys(served: &Database, key: Option<Key>) -> Vec<String> {
    let mut reading = match key {
        Some(key) => Bound::new(served.clone(), key).begin().await.unwrap(),
        None => served.begin().await.unwrap(),
    };
    let keys = sqlx::query_scalar("SELECT org FROM looked ORDER BY org")
        .fetch_all(reading.connection())
        .await
        .unwrap();
    reading.finish().await.unwrap();
    keys
}
